use std::collections::BTreeMap;
use std::ffi::{OsString, c_void};
use std::io::{PipeReader, PipeWriter};
use std::os::windows::ffi::OsStrExt as _;
use std::os::windows::io::{AsRawHandle, FromRawHandle as _, OwnedHandle};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, PoisonError};

use anyhow::{Context as _, Result};
use windows::Win32::Foundation::{
    GENERIC_ALL, HANDLE, HANDLE_FLAG_INHERIT, HWND, LPARAM, SetHandleInformation, WAIT_OBJECT_0,
};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};
#[cfg(test)]
use windows::Win32::System::StationsAndDesktops::SetThreadDesktop;
use windows::Win32::System::StationsAndDesktops::{
    CloseDesktop, CreateDesktopW, DESKTOP_CONTROL_FLAGS, EnumDesktopWindows, HDESK,
};
use windows::Win32::System::Threading::{
    CREATE_NO_WINDOW, CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateProcessW,
    GetExitCodeProcess, INFINITE, PROCESS_INFORMATION, ResumeThread, STARTF_USESTDHANDLES,
    STARTUPINFOW, TerminateProcess, WaitForSingleObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowThreadProcessId, IsWindowVisible,
};
use windows::core::{BOOL, HSTRING, PCWSTR, PWSTR};

use super::{Disturbance, Launch};

static STAGES: AtomicU32 = AtomicU32::new(0);
static INHERITABLE_HANDLES_ARE_OPEN: Mutex<()> = Mutex::new(());

pub struct Stage {
    desktop: HDESK,
    name: Vec<u16>,
}

pub struct Process {
    process: OwnedHandle,
    id: u32,
    _job: OwnedHandle,
}

impl Stage {
    pub fn new() -> Result<Self> {
        let number = STAGES.fetch_add(1, Ordering::Relaxed);
        let name = format!("e2e-{}-{number}", std::process::id());
        // SAFETY: the name outlives the call and every optional pointer is null.
        let desktop = unsafe {
            CreateDesktopW(
                &HSTRING::from(&name),
                PCWSTR::null(),
                None,
                DESKTOP_CONTROL_FLAGS(0),
                GENERIC_ALL.0,
                None,
            )
        }
        .context("cannot create a hidden desktop")?;
        Ok(Self {
            desktop,
            name: name.encode_utf16().chain([0]).collect(),
        })
    }

    pub fn launch(&self, launch: Launch) -> Result<(Process, PipeWriter, PipeReader)> {
        let _until_they_are_closed = INHERITABLE_HANDLES_ARE_OPEN
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        self.launch_with_inheritable_handles(launch)
    }

    fn launch_with_inheritable_handles(
        &self,
        launch: Launch,
    ) -> Result<(Process, PipeWriter, PipeReader)> {
        let (app_in, to_app) = std::io::pipe()?;
        let (from_app, app_out) = std::io::pipe()?;
        let startup = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            lpDesktop: PWSTR(self.name.as_ptr().cast_mut()),
            dwFlags: STARTF_USESTDHANDLES,
            hStdInput: inheritable(&app_in)?,
            hStdOutput: inheritable(&app_out)?,
            hStdError: inheritable(&launch.log)?,
            ..Default::default()
        };
        let environment = environment(&launch);
        let job = job()?;
        let mut started = PROCESS_INFORMATION::default();
        // SAFETY: the desktop name, the environment block and the three handles all outlive the call.
        unsafe {
            CreateProcessW(
                &HSTRING::from(launch.program.as_os_str()),
                None,
                None,
                None,
                true,
                CREATE_NO_WINDOW | CREATE_SUSPENDED | CREATE_UNICODE_ENVIRONMENT,
                Some(environment.as_ptr().cast()),
                None,
                &startup,
                &mut started,
            )
        }
        .with_context(|| format!("cannot start {}", launch.program.display()))?;
        // SAFETY: CreateProcessW gave us both handles and nothing else closes them.
        let (process, thread) = unsafe {
            (
                OwnedHandle::from_raw_handle(started.hProcess.0),
                OwnedHandle::from_raw_handle(started.hThread.0),
            )
        };
        // SAFETY: both handles are open.
        if let Err(error) = unsafe { AssignProcessToJobObject(raw(&job), raw(&process)) } {
            // SAFETY: the process handle is open, and its only thread has not run yet.
            unsafe { TerminateProcess(raw(&process), 1) }?;
            return Err(error).context("cannot tie the app to the runner");
        }
        // SAFETY: the thread handle is open.
        unsafe { ResumeThread(raw(&thread)) };
        let process = Process {
            process,
            id: started.dwProcessId,
            _job: job,
        };
        Ok((process, to_app, from_app))
    }
}

#[cfg(test)]
impl Stage {
    pub fn enter(&self) -> Result<()> {
        // SAFETY: the desktop is open, and the calling thread has no windows yet.
        unsafe { SetThreadDesktop(self.desktop) }.context("cannot enter the hidden desktop")
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        // SAFETY: the desktop is open and only this value closes it.
        let _ = unsafe { CloseDesktop(self.desktop) };
    }
}

impl Process {
    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn wait(&mut self) -> Result<i32> {
        let mut code = 0;
        // SAFETY: the process handle is open and `code` outlives the call.
        unsafe {
            anyhow::ensure!(
                WaitForSingleObject(raw(&self.process), INFINITE) == WAIT_OBJECT_0,
                "cannot wait for the app: {}",
                windows::core::Error::from_thread()
            );
            GetExitCodeProcess(raw(&self.process), &mut code)?;
        }
        Ok(code as i32)
    }
}

pub fn disturbance(pid: u32) -> Option<Disturbance> {
    // SAFETY: GetForegroundWindow has no preconditions.
    let front = unsafe { GetForegroundWindow() };
    if has_visible_window(pid) {
        Some(Disturbance::WindowOnUserDesktop)
    } else if owner(front) == pid {
        Some(Disturbance::Foreground)
    } else {
        None
    }
}

struct Search {
    pid: u32,
    found: bool,
}

fn has_visible_window(pid: u32) -> bool {
    let mut search = Search { pid, found: false };
    // SAFETY: `visit` only runs during this call, while `search` is borrowed for it.
    let _ = unsafe { EnumDesktopWindows(None, Some(visit), LPARAM(&raw mut search as isize)) };
    search.found
}

unsafe extern "system" fn visit(window: HWND, search: LPARAM) -> BOOL {
    // SAFETY: `has_visible_window` passes a pointer to its own `Search`, which nothing else uses meanwhile.
    let search = unsafe { &mut *(search.0 as *mut Search) };
    // SAFETY: any window handle is allowed, even one that is already gone.
    let visible = unsafe { IsWindowVisible(window) }.as_bool();
    search.found |= visible && owner(window) == search.pid;
    true.into()
}

fn owner(window: HWND) -> u32 {
    let mut pid = 0;
    // SAFETY: any window handle is allowed, and `pid` outlives the call.
    unsafe { GetWindowThreadProcessId(window, Some(&mut pid)) };
    pid
}

fn job() -> Result<OwnedHandle> {
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // SAFETY: the new handle has no other owner, and `limits` is the type and size the class asks for.
    unsafe {
        let job = OwnedHandle::from_raw_handle(CreateJobObjectW(None, PCWSTR::null())?.0);
        SetInformationJobObject(
            raw(&job),
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast::<c_void>(),
            size_of_val(&limits) as u32,
        )?;
        Ok(job)
    }
}

fn environment(launch: &Launch) -> Vec<u16> {
    let mut variables: BTreeMap<OsString, OsString> = std::env::vars_os()
        .map(|(name, value)| (name.to_ascii_uppercase(), value))
        .collect();
    for name in &launch.unset {
        variables.remove(&OsString::from(name));
    }
    for (name, value) in &launch.set {
        variables.insert(name.into(), value.clone());
    }
    let mut block: Vec<u16> = variables
        .iter()
        .flat_map(|(name, value)| {
            name.encode_wide()
                .chain([u16::from(b'=')])
                .chain(value.encode_wide())
                .chain([0])
        })
        .collect();
    block.push(0);
    block
}

fn inheritable(handle: &impl AsRawHandle) -> Result<HANDLE> {
    let handle = raw(handle);
    // SAFETY: the caller's borrow keeps the handle open.
    unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT.0, HANDLE_FLAG_INHERIT) }?;
    Ok(handle)
}

fn raw(handle: &impl AsRawHandle) -> HANDLE {
    HANDLE(handle.as_raw_handle())
}
