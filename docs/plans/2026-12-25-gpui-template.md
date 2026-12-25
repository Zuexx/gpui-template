# gpui-template 實作計畫（2026-12-25）

規格：`docs/specs/2026-12-25-gpui-template-design.md`（user 已確認，不再改設計）。規劃 session：Opus。

標「實測」的是 2026-12-25 在 Windows 11、Rust 1.101.0、gpui-kit 1.1.0 上跑過的，程式碼在 `.decisions/gpui-spike/probe/`（gitignore，只在那台電腦，只供參考，正式程式重寫）。標「讀碼」的是看 crates.io 上那個版本的原始碼得到的。

## 總覽

| 順序 | PR | repo | 新的必要檢查 |
|---|---|---|---|
| 0 | 抄 gpui-kit 的兩個 skill | Home | 無（Home 沒有 CI） |
| 1 | 骨架 | gpui-template | `test (windows-latest)`、`macos` |
| 2 | e2e | gpui-template | `e2e (windows-latest)`；`macos` 加看 `e2e (macos-26-intel)` |
| 3 | 檢查 | gpui-template | `deny` |
| 4 | log 和 panic | gpui-template | 無 |
| 5a | new-project | gpui-template | 無 |
| 5b | pointer、Stop hook、文件 | Home | 無 |

規格的第 1 步含 Home 的 skill、第 5 步含 Home 的文件，所以各拆出一個 Home PR，其他照規格的 5 個 PR。

### 每個 PR 共通流程
1. 從 main 開 worktree `gpui-template/.claude/worktrees/<名稱>`，分支 `feat/<名稱>`。
2. 一個單位一個提交：先寫失敗的測試 → 實作到通過 → 提交。
3. 本機全部檢查跑過，貼數字。不在 user 的桌面直接 `cargo run`；PR 2 之前要看畫面，用 `.decisions/gpui-spike/bg.py`。
4. 植入錯誤：每種各推一個 commit 到 PR 分支，等 CI 紅（記 run 連結），再 `git revert` 推上去等綠（記 run 連結）。兩種連結都寫進 PR。
5. 獨立審查：`/next-session --task review`。五個 gpui-template PR 都要；PR 0 是原封不動抄檔，改用 `diff` 證明，不開審查。
6. CI 全過才 `gh pr merge <n> --merge`。用 `gh pr view <n> --json state` 確認 `MERGED` 再刪分支和 worktree。
7. 新的必要檢查在那個 PR 第一次跑綠之後、合併之前加進 main 的分支保護，合併前用 `gh api repos/Zuexx/gpui-template/branches/main/protection --jq .required_status_checks.contexts` 確認。

### 工具鏈
- user 的全域 Rust 是 1.99.1，不要動它的預設版本。repo 的 `rust-toolchain.toml` 鎖 1.101.0，rustup 會自己多裝一份，不影響其他專案。
- 不想裝進 user 的 rustup 時，設 `RUSTUP_HOME` 到暫存資料夾（實測可行）。

---

## 整體結構

```
Cargo.toml              members 一個一個列出，不用 "tools/*"（見 PR 5）
rust-toolchain.toml     1.101.0、clippy、rustfmt
.gitattributes          * text=auto eol=lf；*.otf binary
crates/core             package gpui-template-core
crates/app              package gpui-template，lib gpui_template ＋ bin gpui-template
e2e                     package e2e
xtask                   package xtask（.cargo/config.toml 設 alias）
tools/new-project       package new-project
```

- 資料夾叫 `crates/core`，但 package 不能叫 `core`，會和 Rust 內建的 `core` 撞名。
- `[workspace.package] publish = false`，每個 member 都繼承。沒有這行，cargo-deny 的 `licenses.private` 和 `allow-wildcard-paths` 都不生效（實測會失敗）。
- `[workspace.lints]`，每個 member 寫 `[lints] workspace = true`。漏寫時 cargo 1.101 會警告 `missing_lints_inheritance`（實測）。
- `gpui-kit = "=1.1.0"` 寫在 `[workspace.dependencies]`，只有 `crates/app` 用。

## 跨檔案的設計

### 語言：`tr!` 回傳兩種語言的值，不讀全域狀態
```rust
pub enum Lang { Zh, En }
pub struct Text { zh: Cow<'static, str>, en: Cow<'static, str> }
impl Text { pub fn to(self, lang: Lang) -> Cow<'static, str>; }

tr!("設定", "Settings")                      // Text
trf!("你好，{}！", "Hello, {}!", name)        // Text
```

| | A：全域變數，`tr!` 直接回字串（tauri-template 的做法） | B：`tr!` 回 `Text`，畫面再 `.to(cx.lang())` |
|---|---|---|
| 平行測試 | 同一個 process 的測試會互相改到語言，偶發失敗 | 每個測試的 `App` 各有語言 |
| `core` 的錯誤訊息 | 產生當下就定了語言，切換後畫面上還是舊的 | 切換後重畫就是新語言 |
| 寫法 | 短 | 多一個 `.to(cx.lang())` |

選 **B**。「必要檢查偶發失敗」是規格的反目標。巨集寫法 `tr!("中文", "English")` 和規格一樣，少一種語言就編譯不過。實測：巨集、切換語言後側邊欄跟著換都可行。

gpui-kit 自己的語言（`gpui_kit::component::set_locale`）是整個 process 共用的（讀碼）。所以驗它的測試放在自己的測試執行檔 `crates/app/tests/language.rs`，而且那裡只能有一個測試（同一個執行檔的測試會平行跑），其他 UI 測試不檢查 gpui-kit 的內建字串。

### 設定：一個入口改，其他地方只能讀
```rust
// core
#[serde(rename_all = "snake_case")] pub enum LanguageChoice { System, Zh, En }
#[serde(rename_all = "snake_case")] pub enum AppearanceChoice { System, Light, Dark }
#[serde(default)] pub struct Settings { pub language: LanguageChoice, pub appearance: AppearanceChoice }

pub struct SettingsFile { path: PathBuf }
pub struct Loaded { pub settings: Settings, pub problem: Option<SettingsError> }
impl SettingsFile {
    pub fn load(&self) -> Loaded;                                   // 不會失敗
    pub fn save(&self, settings: &Settings) -> Result<(), SettingsError>;
}

pub struct Places { pub settings: PathBuf, pub logs: PathBuf }
impl Places { pub fn system() -> Option<Self>; pub fn under(home: &Path) -> Self; }

// app
pub struct Preferences { … }                                        // GPUI Global，欄位私有
impl Preferences {
    pub fn install(file: SettingsFile, system_locale: Option<String>, cx: &mut App);
    pub fn change(cx: &mut App, edit: impl FnOnce(&mut Settings));
}
pub trait Speaks { fn lang(&self) -> Lang; }                        // impl for App
```

| | A：GPUI Global，`change` 一次做完存檔、主題、語言、重畫 | B：`Entity<Settings>` 傳給每個畫面，各自訂閱 |
|---|---|---|
| 漏做一件事 | 只有一個入口，不會漏 | 每個訂閱者各做一件，容易漏 |
| 畫面怎麼拿語言 | `cx.lang()` | 每個元件都要多傳一個 Entity |

選 **A**。

- `load`：檔案不存在不算問題。壞掉或讀不到回預設值，並帶 `problem`，由 app 寫 `log::warn!`。log 後端 PR 4 才有，在那之前這行沒有輸出，由 `problem` 的測試驗。
- `save`：寫暫存檔再改名，中途失敗不會留下壞檔。失敗時寫 log，設定頁顯示一行錯誤，這次的選擇照樣生效。
- `Places::system()`：設定在 `dirs::config_dir()/<identifier>/settings.json`。log 在 Windows 是 `%LOCALAPPDATA%\<identifier>\logs`，Mac 是 `~/Library/Logs/<identifier>`。`dirs` 用 `6`，gpui 的依賴樹已經有它。
- e2e 換資料夾：環境變數 `APP_E2E_HOME`，只在 `feature = "driver"` 的版本讀，release 版沒有這個入口。
- 語言「跟系統」：系統語系（`sys-locale`）是 `zh` 開頭就中文，其他英文。

### 主題：顏色放 JSON，Rust 裡一個顏色都不寫
規格說唯一的例外是定義主題顏色的檔案。`gpui-kit` 的 `ThemeSet` 可以從 JSON 讀（讀碼），所以那個檔案是 `crates/app/src/theme.json`，淺色、深色各一組，只寫和預設不同的：`font.family` 是 `Noto Sans TC`，`primary.background`、`button.primary.background` 淺色 `#2f6fed`、深色 `#4c8dff`（小樣 B 的顏色）。`primary.foreground` 也要寫，沒寫會退回一般文字的顏色（讀碼），藍底按鈕的字會看不清楚；定案前看截圖。
- 好處：`cargo xtask lint` 的「不准關規則」不需要任何例外。
- 不能用 `Theme::update` 直接改顏色：`Theme::change` 會從設定重新載入，切換淺深色後就被蓋掉（讀碼）。要把 `light_theme`、`dark_theme` 換掉。

### e2e：流程碰不到 driver 指令、開 app、睡覺、剪貼簿
```rust
pub struct Flow { pub name: &'static str, pub run: fn(&mut App) -> Result<()> }

pub struct App { … }                    // 建構子不公開，只有執行器能開
impl App {
    pub fn click(&mut self, what: impl Into<Find>) -> Result<()>;
    pub fn type_text(&mut self, text: &str) -> Result<()>;
    pub fn press(&mut self, key: Key) -> Result<()>;
    pub fn wait_for(&mut self, what: impl Into<Find>) -> Result<Element>;
    pub fn screenshot(&mut self, name: &str) -> Result<()>;
    pub fn restart(&mut self) -> Result<()>;      // 同一個設定資料夾
}
pub enum Key { Enter, Tab, Escape, Backspace, SelectAll }   // 沒有複製、剪下、貼上
pub struct Find { role: Option<Role>, text: String, state: Option<State> }  // &str、button("…")、nav("…")、choice("…").chosen()
```

| | A：stdin／stdout，一行指令一行回覆 | B：`socket:`（Windows 是 named pipe） |
|---|---|---|
| 平台差異 | 兩個平台一樣 | 要各寫一種連線 |
| app 當掉 | 管線關閉，馬上知道 | 要等逾時 |
| 雜訊 | app 自己印到 stdout 的字會混進來 | 沒有 |

選 **A**。雜訊的處理：只認 `{"ok":` 開頭的行；app 的 log 一律走 stderr。實測：Rust 寫的執行器在隱形桌面逐行對話成功，含開 app 全部 1.3 秒。

實測得到的規則，執行器要照做：
- `Label` 的文字在 `value`，不在 `label`。`find label:"你好，小明！"` 找不到，`find role:label` 才列得出來。所以 `wait_for("…")` 要兩個都查，由執行器比對。app 裡要被找到的文字一律用 `Label`，不用另外標角色。
- 「打招呼」同時是側邊欄項目（`treeitem`）和按鈕（`button`），不指定角色時 driver 會說有多個符合。
- `Button::selected(true)` 只改外觀，driver 看不到。設定頁的選項要同時寫 `.toggled(…)`，driver 才有 `checked`（讀碼）。
- 任何一個指令失敗過，app 結束時就是 exit code 1。所以等待用 `find`（找不到不算失敗），不要用會失敗的 `click` 去試。
- 等待之間送 `wait 50` 給 driver，不用 `std::thread::sleep`。等回覆用另一條執行緒讀 stdout，加 `recv_timeout`。這樣執行器自己也不用關 clippy 規則。

### xtask lint：用現成的 lexer
| | A：`ra-ap-rustc_lexer`（鎖死版本） | B：把 `rust-comments.ts` 的手寫 lexer 翻成 Rust | C：`syn` |
|---|---|---|---|
| 註解 | 有 | 有 | 拿不到 |
| 巢狀註解、raw string、`'a` 和 `'中'` | rustc 自己的 | 自己維護 | — |

選 **A**，鎖 `=0.145.0`：之後的版本要 `unicode-properties` 0.1.4 以上，和 GPUI 0.3.0 鎖的 `=0.1.3` 衝突。實測：在 1.101.0 編得過，註解、文件註解、raw string、`allow(` 都分得出來。

### log：flexi_logger
| | A：`flexi_logger` | B：`tracing-appender` | C：`log4rs` |
|---|---|---|---|
| 照大小輪替、留 N 個 | 有 | 0.2.6 只有照時間（讀碼） | 有，但設定複雜 |

選 **A**，`=0.32.1`、`default-features = false`。實測：寫 26 MB，剩 2 個 5,000,034 bytes 的舊檔和目前的檔案，panic 訊息有寫進去。它是寫超過才換檔，所以上限會多出最多一行，測試照這個寫。gpui 用的也是 `log`，會進同一個檔案。

---

## PR 0：Home 抄 skill

分支 `chore/gpui-kit-skills`（Home）。
1. 從 `longbridge/gpui-kit` 的 `v1.1.0`（commit `69b14e8f8481e4e675b179c38dfff33e29b304f5`）抄 `skills/gpui-kit/`、`skills/gpui-kit-design-guides/` 到 `.claude/skills/`，不改任何字。
2. `LICENSE-APACHE` 抄成 `.claude/skills/LICENSES/gpui-kit-APACHE.txt`。
3. `.gitignore` 加 `/gpui-template/`。
4. 驗：在暫存資料夾 checkout 那個 tag，`diff -r` 兩個資料夾沒有差異，輸出貼進 PR；`pnpm check` 過。

這兩個 skill 會教 `use gpui_kit::*`，和我們的 clippy 規則相反。不改 skill；PR 3 的規則會擋，錯誤訊息寫清楚改法。

---

## PR 1：骨架

### 建 repo（做一次，直接在 main）
1. `gh repo create Zuexx/gpui-template --public`，clone 到 `./gpui-template`。
2. 第一個 commit：`.gitignore`、`.gitattributes`、`README.md`、`PLAN.md`、`HANDOFF.md`、`TEMPLATE.md`、`CLAUDE.md`（照 tauri-template，內容是 `@PLAN.md`、`@HANDOFF.md`）。
3. 同一個 commit 把 Home 的 `docs/specs/2026-12-25-gpui-template-design.md`、`design/gpui-template-demo.html` 和這份計畫搬進來，Home 那邊刪掉（三個檔案在 Home 都沒提交過，搬之前先確認新 repo 已經推上去）。
4. 之後 `/next-session` 用 `--repo gpui-template`，交接寫在它自己的 `HANDOFF.md`。

分支 `feat/skeleton`。

### 單位
| # | 內容 | 先寫的測試 |
|---|---|---|
| 1 | workspace、工具鏈、`crates/core` 空殼、`.github/workflows/test.yml` | CI 兩個平台跑得起來 |
| 2 | `Lang`、`Text`、`tr!`、`trf!`、系統語系判斷 | 兩種語言、帶參數；`zh-TW`、`zh_CN`、`en-US`、`None` |
| 3 | `Greeter`：`greet(&mut self, name) -> Result<Greeting, GreetError>`，含次數 | 去頭尾空白；空名字是錯誤而且次數不加；次數累加；兩種語言的文字 |
| 4 | `Settings`、`SettingsFile`、`Places` | 存了再讀一樣；沒有檔案是預設值而且沒有 `problem`；壞 JSON、不認得的值、路徑是資料夾都回預設值並帶 `problem`；資料夾不存在時 `save` 會建 |
| 5 | `crates/core/tests/no_gpui.rs` | `cargo tree -p gpui-template-core -e normal,build,dev --target all --prefix none --locked`，除了自己以外沒有 `gpui` 開頭的套件。`crates/core` 自己的名稱用 `env!("CARGO_PKG_NAME")` 排除 |
| 6 | `crates/app`：字型、`theme.json`、`Preferences`、`main.rs` | `theme.json` 讀得進來、兩種模式都有；切到深色再切回淺色，主色還是我們的；字型家族是 `Noto Sans TC` |
| 7 | `Shell`（標題列、側邊欄）、`GreetPage` | 下面「UI 測試」 |
| 8 | `SettingsPage` | 下面「UI 測試」 |
| 9 | gpui-kit 的語言 | `tests/language.rs`：點 English 後 `gpui_kit::component::locale()` 是 `en`，點中文後是 `zh-TW`；兩種語言走過每一頁，除了「English」「中文」和輸入的名字，沒有一句一樣 |

字型：`notofonts/noto-cjk` commit `165c01b46ea533872e002e0785ff17e44f6d97d8` 的 `Sans/SubsetOTF/TC/NotoSansTC-Medium.otf`、`NotoSansTC-Bold.otf`，和 `Sans/LICENSE`，放 `crates/app/fonts/`。SHA-256：
- Medium `bf206dca0975779bac71cb49a037a364156ca98a0c431b1b7d6b29fb8952ac7e`
- Bold `55420b259eb119bf5f2a0aadba10cf9d736c12d64ab93e78546d69ef5f43558b`

畫面數字照小樣 B：視窗 960×600；標題列用 `TitleBar`；內容 `p_8`、`gap_6`；頁標題 22px 粗體；表單寬 480；結果 20px，次數用小字、`muted_foreground`。圖示 `IconName::Inbox`、`IconName::Settings`。

### UI 測試（`crates/app/tests/ui/`，一個執行檔）
每個測試用自己的暫存設定資料夾。
- 輸入「小明」按打招呼 → 「你好，小明！」、打過 1 次；再按一次 → 2 次。
- 名字空的按打招呼 → 顯示錯誤，沒有結果。
- 點側邊欄換頁，目前的項目是 `selected`。
- 切 English：側邊欄、按鈕、**輸入框的提示字**都換。提示字是建立時給的，要在語言改變時呼叫 `InputState::set_placeholder`，最容易漏。
- 已經有打招呼結果時切語言，結果也換。
- 切深色 → `cx.theme().is_dark()`，設定檔內容跟著變；用同一個資料夾重開，選擇還在。
- 「跟系統」時系統外觀改變 → 跟著變；選淺色時不變。gpui 0.3.0 的 `simulate_appearance_change` 從外面呼叫不到（讀碼），所以把處理寫成 `Preferences::system_appearance_changed(WindowAppearance, cx)`，測試直接呼叫它。`observe_window_appearance` 接到它的那一行沒有自動測試，列進手動驗收清單。
- 存檔失敗（設定路徑是一個資料夾）→ 設定頁顯示錯誤，畫面照樣切換。
- 輸入框的複製貼上（規格把它放在 UI 測試，因為 e2e 不測）。

陷阱：測試檔不能 `use gpui_kit::*`，會蓋掉 `#[test]`，編譯器只說 `recursion limit reached`。`detach_and_log_err` 要 `use gpui_kit::TaskExt as _`。

### CI：`test.yml`
`test` job，Windows、Mac 兩個平台，`fail-fast: false`：checkout → `rustup show`（照 `rust-toolchain.toml` 安裝）→ `Swatinem/rust-cache@v2` → `cargo fmt --all --check` → `cargo clippy --workspace --all-targets --locked -- -D warnings` → `cargo test --workspace --locked`。
- Mac 編 GPUI 會呼叫 `xcrun metal`（讀碼）。runner 沒有 Metal 工具鏈時，加一步 `xcodebuild -downloadComponent MetalToolchain`。
- YAML 裡不寫註解。

合併前開分支保護：`test (windows-latest)`、`macos` 必要、`enforce_admins: true`、不准強制推送（和 tauri-template 一樣）。

### 植入錯誤
| 植入 | 預期 |
|---|---|
| `GreetPage` 按下後不更新結果 | UI 測試失敗 |
| `crates/core/Cargo.toml` 加 `gpui-kit` | `no_gpui` 失敗 |

---

## PR 2：e2e

分支 `feat/e2e`。

### 單位 1：先確認 CI 開得了視窗（做不到就停）
1. 寫最小的執行器：開 app、`windows`、`click`、`screenshot`、`quit`，並記錄視窗出現在哪個桌面、前景是誰。Windows 可參考 `.decisions/gpui-spike/probe/e2e/src/main.rs`。
2. 開草稿 PR，在 `windows-latest`、`macos-26-intel` 跑，截圖用 artifact 抓下來**親眼看過**，不能只看 `ok:true`。
3. 判斷：
   - 任何一個平台截不出正常的圖 → 停下來，寫清楚錯誤和試過的方法，找 user 改規格「驗證」一節。
   - Mac 的視窗出現在畫面上，或變成前景 → 照規格的已知風險處理：本機不跑 Mac 的 e2e，執行器在 Mac 沒有 `CI` 環境變數時直接停止並說明，CI 照跑。這項不用再問。
- 風險點：Windows runner 沒有顯示卡，GPUI 要用軟體的 D3D11 裝置，還沒驗過。

### 單位
| # | 內容 | 先寫的測試 |
|---|---|---|
| 2 | `driver` feature；`crates/app/src/lib.rs` 的 `#[cfg(all(feature = "driver", not(debug_assertions)))] compile_error!("the driver must never be in a release build")`；`APP_E2E_HOME` | CI 步驟：`cargo check -p gpui-template --release --features driver` 要失敗，而且訊息有那句話 |
| 3 | 協定：指令加引號、解析回覆、略過雜訊 | 含空白、引號、反斜線、換行的字；雜訊行；`ok:false` |
| 4 | `App`、`Find`、等待 | 用假的 driver（記憶體裡的一對管線）：等到才回來；`value` 也比對得到；多個符合時的錯誤有角色提示；逾時的錯誤列出看得到的文字 |
| 5 | Windows 的 `Stage` | 隱形桌面開得起來；app 開在一般桌面時 `disturbance` 回報 `WindowOnUserDesktop`，這個測試只在 CI 跑 |
| 6 | Mac 的 `Stage` | 前景用 `NSWorkspace.frontmostApplication`，畫面上的視窗用 `CGWindowListCopyWindowInfo` |
| 7 | 執行器：流程表、暫存資料夾、失敗截圖、至少一張截圖 | 沒截圖的流程算失敗；流程失敗時有 `failed.png` 和 `app.log` |
| 8 | 四個流程 | — |
| 9 | `xtask e2e [流程]`、CI 的 `e2e` job | 不認得的流程名稱要報錯並列出全部名稱 |

### Windows 的 `Stage`
- `CreateDesktopW`（每次執行一個名稱）→ `CreateProcessW`，`STARTUPINFOW.lpDesktop` 指到它。標準函式庫的 `Command` 不能指定桌面，所以要自己呼叫。
- stdin、stdout 用 `std::io::pipe`，只把子程序那端設成可繼承。stderr 導到 `app.log`。
- app 放進 Job Object，設 `KILL_ON_JOB_CLOSE`：執行器中途死掉時，看不見的 app 不會留在 user 的電腦上。
- 監看執行緒整段時間大約每 16 ms 檢查一次（Windows 計時器的精度，要求 5 ms 也一樣）（用 `recv_timeout` 等停止訊號，不用 sleep）：`EnumDesktopWindows(None, …)` 有 app 的可見視窗，或 `GetForegroundWindow` 屬於 app，流程就失敗。
- `unsafe` 集中在這個檔案，每塊寫 `// SAFETY:`。

### 執行器
- `GPUI_KIT_DRIVER=stdin`、`GPUI_KIT_DRIVER_SIZE=960x600`、`APP_E2E_HOME=<暫存>`；清掉 `GPUI_KIT_DRIVER_FOREGROUND`。
- 逾時：第一個回覆 30 秒，每次等待 10 秒，結束 5 秒後強制關掉並算失敗。
- `click` 會先等到目標出現而且可以按。
- 輸出在 `e2e/out/<流程>/`：`01-<名稱>.png`、`failed.png`、`app.log`。
- `xtask e2e` 用 `cargo build --message-format=json-render-diagnostics` 的 `executable` 找執行檔，不自己猜 `target` 路徑。

### 流程
| 流程 | 步驟 | 截圖 |
|---|---|---|
| `greet` | 空名字按下 → 錯誤；輸入「小明」→「你好，小明！」、1 次；再按 → 2 次 | 錯誤、結果 |
| `language` | 設定 → English → 側邊欄是 `Settings`；回打招呼頁，按鈕是英文；切回中文 | 中、英 |
| `appearance` | 深色 → 選項是 `checked`；淺色 | 深、淺 |
| `restart` | 選 English、深色 → `restart` → 兩個選擇都還在，畫面是英文 | 重開後 |

暫存資料夾一開始是空的，語言會跟 runner 的系統走。除了 `restart`，流程開始前由執行器先寫一份 `language: zh, appearance: light` 的設定檔；`restart` 也從這份開始。

### CI
`e2e` job，兩個平台：`cargo xtask e2e`；`actions/upload-artifact@v4`，`if: always()`，名稱 `e2e-<平台>`。release 編不過的檢查只在 Windows 跑。

穩定度：同一個 commit 用 `gh run rerun --job` 再跑 3 次，都要綠。有一次紅就找原因。

### 植入錯誤
| 植入 | 預期 |
|---|---|
| `Preferences::change` 不存檔 | `restart` 失敗，artifact 有 `failed.png` |
| 拿掉 `compile_error!` | release 檢查那一步失敗 |
| app 改開在一般桌面（`lpDesktop` 不設） | 執行器判失敗，訊息說視窗出現在 user 的桌面。**只在 CI 上試** |

PR 附兩個平台、中英、深淺色的截圖。

---

## PR 3：檢查

分支 `feat/checks`。

### 單位 1：clippy
`Cargo.toml`：`disallowed_methods`、`wildcard_imports`、`unwrap_used` 都是 `deny`。`clippy.toml`：`allow-unwrap-in-tests = true`，`disallowed-methods` 每條的 `reason` 寫根本原因和改法。

| 路徑（要寫 `gpui::`，不是 `gpui_kit::`） | `reason` 的重點 |
|---|---|
| `gpui::App::open_window` | driver 看不到這個視窗；用 `gpui_kit::open_window` |
| `gpui::StatefulInteractiveElement::on_click` | 沒有鍵盤操作和焦點；用 `Button` 等元件 |
| `gpui::rgb`、`gpui::rgba`、`gpui::hsla` | 切換主題時不會變；用 `cx.theme()`，新顏色加在 `theme.json` |
| `std::thread::sleep` | 會卡住畫面；app 用 `cx.background_executor().timer`，e2e 用 `wait_for` |
| `gpui::Task::detach` | 錯誤會不見；用 `detach_and_log_err`，或把 `Task` 存在畫面的 struct |

實測：以上每一條加上 `use gpui_kit::*`、`unwrap()` 都抓得到，`Button::on_click` 不會誤擋。

防止規則失效的測試：
- `crates/app/examples/forbidden.rs`，每種錯一個函式，`required-features = ["forbidden-fixture"]`，平常不會編到。
- `xtask/tests/clippy_rules.rs` 對它跑 `cargo clippy --message-format=json`，檢查每個函式都有對應的錯誤和 `reason`，而且正常的 `Button::on_click` 沒有。測試裡再呼叫 cargo 不會卡住（實測）。

### 單位 2–4：`cargo xtask lint`
```rust
pub enum Rule { Comment, ExternalWithoutUrl, UntranslatedText, SilencedLint }   // 每個有 message()
pub struct Violation { file: String, line: usize, column: usize, rule: Rule }
```
檔案清單用 `git ls-files --cached --others --exclude-standard "*.rs"`，`target/`、worktree 自然排除。

| # | 規則 | 範圍 | 測試案例 |
|---|---|---|---|
| 2 | 註解：照 `rust-comments.ts`，允許 `// SAFETY: …`、`// EXTERNAL(<網址>): …`、第一個 token 之前的 `@generated` | 全部 `.rs` | 把 Home `lint/tests/rust-comments.test.ts` 的案例搬過來，含 `#[doc = "…"]`、巢狀註解、字串裡的 `//` |
| 3 | 中文字串沒包 `tr!`、`trf!` | `crates/*/src/`，`*_tests.rs` 除外 | 一般字串、raw string、`format!` 裡的；`tr!` 前兩個參數放行，`trf!` 第三個以後的不放行；全形標點也算 |
| 4 | `allow(`、`expect(` 屬性，含 `#![…]`、`cfg_attr` 裡面的 | 全部 `.rs`，沒有例外 | `.expect("…")` 方法、叫 `allow` 的函式不誤擋 |

單元測試放 `foo_tests.rs`，用 `#[cfg(test)] mod foo_tests;` 引入。寫在同一個檔案的 `mod tests` 裡有中文會被擋，訊息說明搬去哪。

### 單位 5：`xtask` 其他指令
- `check`：fmt → lint → clippy → test，第一個失敗就停，印出失敗的是哪一步。
- `deny`：`cargo deny check licenses bans sources`；沒裝時說 `cargo install cargo-deny --locked`。
- 任何指令開頭：`core.hooksPath` 不是 `.githooks` 就設。測試用暫存 repo，跑兩次結果一樣。
- `.githooks/pre-commit`：`set -e`、`unset $(git rev-parse --local-env-vars)`、`cargo xtask check`。測試照 tauri-template 的 `githooks.test.ts`：git 的環境變數不會傳下去。

### 單位 6：`deny.toml`、`audit.yml`
- `deny.toml` 照 tauri-template，授權多 `0BSD`、`BSL-1.0`。
- 多一條 `[[bans.features]] crate = "gpui-kit"、deny = ["driver-in-release"]`：這個 feature 會讓 release 版也能開 driver，是反目標第一條。實測擋得到。
- `deny` job：ubuntu、`EmbarkStudios/cargo-deny-action@v2`。
- `audit.yml`：照 tauri-template，拿掉 `pnpm-audit`，路徑改 `Cargo.lock`。

CI 的 `test` job 改成 `cargo xtask check`，和 pre-commit 同一個指令。

### 植入錯誤
- clippy 表格每一種各一個，寫在 `crates/app/src/`。可以放在同一個 commit，確認 log 裡每一種都有。
- 一行註解；一句沒翻譯的中文；一個 `#[allow(…)]`。同上，一個 commit。
- 一個純 GPL-3.0 的小套件 → `deny` 失敗。
- 刪掉 `clippy.toml` 的一條 → `clippy_rules` 失敗。
- `audit.yml` 手動觸發一次綠。開 issue 那段是照抄 tauri-template 驗過的，不重驗。

---

## PR 4：log 和 panic

分支 `feat/logging`。

```rust
struct LogPolicy { level: LevelFilter, sink: Sink }
enum Sink { Stderr, Folder(PathBuf) }
fn log_policy(debug: bool, places: &Places, e2e: bool) -> LogPolicy;
```
| 情境 | 等級 | 去哪 |
|---|---|---|
| 開發 | debug | stderr（不能用 stdout，會混進 driver 的回覆） |
| e2e | debug | stderr，執行器存成 `app.log` |
| 正式版 | info | `places.logs`，5,000,000 bytes 換檔，留 2 個舊檔 |

### 單位
1. `log_policy` 和測試（照 tauri-template 的 `logging_tests.rs`）。
2. 啟動 logger。log 資料夾建不起來時改走 stderr，不能讓 app 開不起來。
3. panic hook：訊息和 backtrace 寫 log → flush → 呼叫原本的 hook。測試 `crates/app/tests/panic_log.rs`，自己一個執行檔（logger 整個 process 只有一個）。
4. 輪替測試 `tests/log_rotation.rs`，自己一個執行檔：寫 26 MB，剩 3 個檔案，每個不超過 5,000,000 bytes 加一行。
5. 壞掉的設定檔：啟動後 log 有一筆 warn（補上 PR 1 還驗不到的那段）。
6. log 內容一律英文：PR 3 的中文規則已經擋住。

植入錯誤：拿掉 panic hook → `panic_log` 失敗。

---

## PR 5a：new-project

分支 `feat/new-project`。`cargo run -p new-project -- <目標資料夾> --name "<顯示名稱>" [--id <identifier>]`

### 單位
| # | 內容 | 測試 |
|---|---|---|
| 1 | `Names`：代號檢查、預設 identifier | 照 `new-project.test.ts` 的案例 |
| 2 | 換名，順序固定：`dev.zuexx.gpuitemplate`、`gpui_template`、`GPUI Template`、`gpui-template` | 四種都換；`gpui-kit`、`gpui_kit` 不變 |
| 3 | 複製規則。跳過 `TEMPLATE.md`、`tools/new-project/`、`design/gpui-template-demo.html`、`docs/specs/`、`docs/plans/` 的內容 | 不是 UTF-8 的檔案原樣複製（字型） |
| 4 | 快照：`git archive HEAD` 解到暫存資料夾 | 沒提交的改動、沒追蹤的檔案不會帶過去 |
| 5 | 收尾：拿掉 `Cargo.toml` 的 `tools/new-project` 那行；版號 `0.1.0-beta.0`；`HANDOFF.md`、`PLAN.md` 換成空白版；`cargo update --workspace`；`git init -b main`、提交 | 端到端：產生一個專案，`git grep` 四個舊名稱是 0 筆，`cargo metadata --locked` 過，`git status` 乾淨；目標不是空的就停止而且沒動到任何檔案 |

- `members` 要一個一個列。寫 `"tools/*"` 而資料夾是空的，cargo 會直接報錯（實測）。
- 換名後 `Cargo.lock` 要用 `cargo update --workspace` 重整，新專案的 CI 才能用 `--locked`。
- 端到端測試放在 `cargo test`，不編譯新專案。

### 手動驗一次，結果寫進 PR 和 `TEMPLATE.md`「驗收紀錄」
產生測試專案 → `cargo xtask check`、`cargo xtask e2e`、`cargo xtask deny` 全過 → 找不到舊名稱 → 刪掉。

植入錯誤：換名漏掉 `GPUI Template` → 端到端測試失敗。

## PR 5b：Home

分支 `feat/gpui-template-pointer`。
1. **Stop hook**：`lint/stop-hook.ts` 認得有 `xtask/Cargo.toml` 的 checkout，session 動到 `.rs` 時跑 `cargo xtask lint`。
   - `knownCheckouts()` 目前只看 `SYNCED_REPOS`。另外加 `XTASK_REPOS = ["gpui-template"]`，不放進 `SYNCED_REPOS`，因為這個 repo 不從 Home 同步。
   - `checksFor` 開頭「沒有 node_modules 就跳過」只適用 npm 的 repo，要先分流。
   - 找不到 `cargo` 時只提醒，不擋。
   - 測試：暫存 repo 放一個沒有依賴的小 `xtask`，成功、失敗、只改 `.md` 不跑，三種。
2. `AGENTS.md`「Other Repos」加 pointer。
3. `docs/coding-standards.md`「已強制」加 GPUI 一節：clippy 表、三項 lint、例外只有 `theme.json`；寫明 gpui-kit skill 教的 `use gpui_kit::*` 在這裡不能用。
4. `docs/workflow.md`「實測」加：GPUI 專案跑 `cargo xtask e2e`，Windows、Mac 都能跑（Mac 本機能不能跑看 PR 2 的結果），不直接 `cargo run`。
5. `pnpm check` 過。

---

## 還沒驗證，做到那一步才知道
| 事 | 在哪驗 | 不行怎麼辦 |
|---|---|---|
| GitHub Windows 能不能在隱形桌面畫圖、截圖 | PR 2 單位 1 | 停，找 user 改規格 |
| GitHub Mac 能不能開視窗截圖 | PR 2 單位 1 | 停，找 user 改規格 |
| Mac 的背景模式會不會打斷 user | PR 2 單位 1 | 規格已定：本機不跑，只在 CI 跑 |
| GitHub Mac 有沒有 Metal 工具鏈 | PR 1 單位 1 | 加安裝步驟 |
| 系統切換淺深色時 app 跟著變 | 最後給 user（切一次系統外觀） | 修 `observe_window_appearance` 的接線 |
| 真的輸入法 | 最後給 user | 規格「等 user」那一節 |
