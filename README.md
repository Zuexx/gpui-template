# GPUI Template

純 Rust 的桌面 app，UI 用 [GPUI](https://github.com/zed-industries/gpui) 和 [gpui-kit](https://github.com/longbridge/gpui-kit)。沒有 WebView，也不需要 Node。支援 Windows、macOS。

## 需要
- [Rust](https://rustup.rs/)。版本鎖在 `rust-toolchain.toml`，rustup 會自己裝。
- macOS：Xcode（編譯 GPUI 的 shader 要用 Metal 工具鏈）。Windows：Microsoft C++ Build Tools。

## 常用指令

| 指令 | 用途 |
| --- | --- |
| `cargo run -p gpui-template` | 開 app |
| `cargo xtask check` | 提交前要過的全部檢查：格式、lint、clippy、測試 |
| `cargo xtask lint` | 只查註解、沒翻譯的中文、在程式裡關掉規則、固定色票的顏色 |
| `cargo xtask deny` | 依賴的授權、禁用套件和來源。要先 `cargo install cargo-deny --locked` |
| `cargo test --workspace --locked` | 全部測試，含不開視窗的 UI 測試 |
| `cargo xtask e2e [流程]` | 開真的 app 跑 `e2e/flows/`，截圖在 `e2e/out/<流程>/`。Windows 開在看不見的桌面，不會打斷你；macOS 只在 CI 跑 |

第一次跑任何 `cargo xtask` 指令時，會把 git 的 hook 指到 `.githooks/`，之後每次提交前自動跑 `cargo xtask check`。

推到 main 或開 PR 時，`.github/workflows/test.yml` 在 Windows 和 macOS 跑 `cargo xtask check` 和 e2e（截圖在那次 run 的 artifact `e2e-<平台>`），在 Linux 跑 `deny`。`audit.yml` 每週一和 `Cargo.lock` 改動時查漏洞，失敗就開 issue。

## 資料夾結構

```
crates/core/         邏輯、設定檔、中英切換，程式裡叫 app_core。不能依賴 GPUI，tests/no_gpui.rs 會擋
crates/app/          畫面，程式裡叫 app
  src/main.rs        開視窗
  src/shell.rs       標題列、側邊欄、換頁
  src/greet_page.rs  打招呼頁
  src/settings_page.rs  設定頁
  src/preferences.rs 設定的唯一入口：Preferences::change 一次做完存檔、主題、語言
  src/logging.rs     log 寫去哪、panic 怎麼留紀錄
  src/theme.json     和 gpui-kit 預設不同的顏色和字型，其他地方不寫顏色
  fonts/             內嵌的 Noto Sans TC（SIL OFL 1.1）
  tests/ui/          UI 測試
  tests/harness/     UI 測試共用的操作
  examples/forbidden.rs  規則會擋的寫法，平常不會編到
e2e/
  flows/             e2e 流程，一個檔案一個
  src/               執行器：開 app、等待、截圖、確認沒打斷使用者。driver 的指令只出現在這裡
  fake-app/          測試執行器用的假 app
xtask/               cargo xtask 的指令
design/              介面小樣
docs/specs, plans    規格與計畫
```

## 中英切換
文字寫成 `tr!("中文", "English")` 或 `trf!("你好，{}！", "Hello, {}!", name)`，少一種語言就編譯不過。它回傳兩種語言的 `Text`，畫面再用 `.to(cx.lang())` 取出目前的語言，所以切換後畫面會跟著變。

## 設定
存在系統設定資料夾的 `dev.zuexx.gpuitemplate/settings.json`。檔案壞掉或讀不到時用預設值，app 照常打開，log 留一筆警告。

## log 和 panic
程式裡用 `log::info!`、`log::warn!` 這些寫，內容一律英文。

| 版本 | 等級 | 寫去哪 |
| --- | --- | --- |
| 開發 | `debug` 以上 | 終端機（stderr） |
| e2e | `debug` 以上 | `e2e/out/<流程>/app.log` |
| 正式版 | `info` 以上 | Windows `%LOCALAPPDATA%\dev.zuexx.gpuitemplate\logs`，macOS `~/Library/Logs/dev.zuexx.gpuitemplate` |

正式版寫進裡面的 `gpui-template` 資料夾，目前的檔案是 `rCURRENT.log`，滿 5 MB 換檔，留 2 個舊檔。panic 的訊息和 backtrace 會先寫進 log。

同時開兩個 app 時各寫各的：第二個寫進 `gpui-template-2`，最多到 `-9`。檔案打不開、舊檔刪不掉時也換下一個資料夾，新的 log 第一行會寫原因。所以找 log 時每個資料夾的 `rCURRENT.log` 都要打開，比最後一個有時間的行，最晚的才是剛才那個。不要看檔案的修改時間：app 還開著時，Windows 顯示的是舊的。

要找 app 為什麼當掉，在每個資料夾的全部 `.log` 檔搜尋 `panicked at`，用那一行的時間認是哪一次。舊檔（`r00000.log` 這類）也要找：當掉後又寫滿 5 MB 的話，那一行已經換到舊檔裡。也不要只看檔尾：當掉後重開過的話，後面還有新的 log。原因寫在 `panicked at` 的下一行，再後面是幾十行沒有時間的 backtrace。同一次當掉可能有連著兩個 `panicked at`，下一行寫 `cannot unwind` 的那個不是原因，看它前面那個。

`.lock` 檔用來記住資料夾有人在用，不用理它。資料夾建不起來或九個都不能用時改寫到 stderr，app 照常打開；Windows 正式版沒有終端機，這時要從別的程式接走 stderr 才看得到。

Windows 把正式版給別人時，`target\release\gpui_template.pdb` 要和 exe 放在同一個資料夾，檔名不能改。少了它，log 裡的 backtrace 幾乎全是 `<unknown>`，事後也補不回來；panic 的訊息和行號還在。

## 會被擋下的寫法
錯誤訊息都寫了該怎麼改。規則在三個地方：
- `Cargo.toml` 的 `[workspace.lints]` 和 `clippy.toml`：直接開視窗、在 `div` 上 `on_click`、寫死顏色、`sleep`、`Task::detach`、`use …::*`（`prelude::*` 可以）、`unwrap`（測試可以）。每一種在 `crates/app/examples/forbidden.rs` 都有一個例子，`xtask/tests/clippy_rules.rs` 確認它們還擋得到。
- `xtask/src/lint/`：註解、沒包在 `tr!`／`trf!` 的中文、`allow` 和 `expect` 屬性、gpui-kit 固定色票的顏色（`red_500()`、`red(500)`）。
- `deny.toml`：授權、禁用套件、來源。

`tests/` 裡的檔案第一行要寫 `#![cfg(test)]`，clippy 才會把 `#[test]` 以外的輔助函式也當成測試，允許 `unwrap`。

加新的 crate 時，它的 `Cargo.toml` 要有 `[lints] workspace = true`；加新的 feature 時，要列進 `xtask/src/check.rs` 的 `CLIPPY`。漏了測試會失敗。

clippy 只看開發版，看不到 `#[cfg(not(debug_assertions))]` 裡的程式。開發版和正式版要不同時寫 `if cfg!(debug_assertions)`，兩邊都會編、都會檢查。

## 加一頁
在 `crates/app/src/` 加畫面，再到 `shell.rs` 的 `Page` 加一項、`sidebar` 加一個連結。側邊欄連結的 id 同時是無障礙 id，UI 測試用 `screen.go_to("nav-…")` 找它。

## 加一個 e2e 流程
在 `e2e/flows/` 加一個檔案，再列進 `e2e/flows/main.rs` 的 `FLOWS`。流程從中文、淺色和空的設定資料夾開始，至少要截一張圖。app 寫的 log 用 `app.log()` 讀。用畫面上的文字找東西：`button("打招呼")`、`nav("設定")`、`choice("深色").chosen()`；直接寫 `"你好，小明！"` 是不管角色。要被找到的文字在 app 裡用 `Label`。等待都由執行器做，流程不用 sleep。複製貼上寫在 UI 測試，因為隱形桌面和你共用剪貼簿。
