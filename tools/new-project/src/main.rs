use std::path::Path;
use std::process::ExitCode;

use anyhow::{Context as _, Result};
use new_project::create;

const TEMPLATE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const USAGE: &str =
    "用法：cargo run -p new-project -- <目標資料夾> --name \"<顯示名稱>\" [--id <identifier>]";

#[derive(Default)]
struct Request {
    project: Option<String>,
    name: Option<String>,
    identifier: Option<String>,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("停止：{error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let request = parse(std::env::args().skip(1)).context(USAGE)?;
    let project = request.project.context(USAGE)?;
    let name = request.name.context(USAGE)?;
    let identifier = request.identifier.as_deref();
    create(
        Path::new(TEMPLATE),
        Path::new(&project),
        &name,
        identifier,
        &[],
    )?;
    println!("完成：{project}\n下一步：從 Home 開 claude，用 /grill-me 開始。");
    Ok(())
}

fn parse(mut arguments: impl Iterator<Item = String>) -> Option<Request> {
    let mut request = Request::default();
    while let Some(argument) = arguments.next() {
        let (place, value) = match argument.as_str() {
            "--name" => (&mut request.name, arguments.next()?),
            "--id" => (&mut request.identifier, arguments.next()?),
            option if option.starts_with('-') => return None,
            _ => (&mut request.project, argument),
        };
        if place.replace(value).is_some() {
            return None;
        }
    }
    Some(request)
}
