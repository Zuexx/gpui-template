# GPUI Template

用純 Rust 快速開新桌面 app 的起點，UI 用 [GPUI](https://github.com/zed-industries/gpui) 和 [gpui-kit](https://github.com/longbridge/gpui-kit)。沒有 WebView，也不需要 Node。支援 Windows、macOS。

## 需要
- [Rust](https://rustup.rs/)。版本鎖在 `rust-toolchain.toml`，rustup 會自己裝。
- macOS：Xcode（編譯 GPUI 的 shader 要用 Metal 工具鏈）。Windows：Microsoft C++ Build Tools。

## 常用指令

| 指令 | 用途 |
| --- | --- |
| `cargo run -p gpui-template` | 開 app |
| `cargo test --workspace --locked` | 全部測試，含不開視窗的 UI 測試 |
| `cargo xtask e2e [流程]` | 開真的 app 跑 `e2e/flows/`，截圖在 `e2e/out/<流程>/`。Windows 開在看不見的桌面，不會打斷你；macOS 只在 CI 跑 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | clippy，警告就算失敗 |
| `cargo fmt --all --check` | 格式 |

推到 main 或開 PR 時，`.github/workflows/test.yml` 在 Windows 和 macOS 跑格式、clippy、測試和 e2e。截圖在那次 run 的 artifact `e2e-<平台>`。

## 資料夾結構

```
crates/core/         邏輯、設定檔、中英切換。不能依賴 GPUI，tests/no_gpui.rs 會擋
crates/app/
  src/main.rs        開視窗
  src/shell.rs       標題列、側邊欄、換頁
  src/greet_page.rs  打招呼頁
  src/settings_page.rs  設定頁
  src/preferences.rs 設定的唯一入口：Preferences::change 一次做完存檔、主題、語言
  src/theme.json     和 gpui-kit 預設不同的顏色和字型，其他地方不寫顏色
  fonts/             內嵌的 Noto Sans TC（SIL OFL 1.1）
  tests/ui/          UI 測試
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
存在系統設定資料夾的 `dev.zuexx.gpuitemplate/settings.json`。檔案壞掉或讀不到時用預設值，app 照常打開。

## 加一頁
在 `crates/app/src/` 加畫面，再到 `shell.rs` 的 `Page` 加一項、`sidebar` 加一個連結。側邊欄連結的 id 同時是無障礙 id，UI 測試用 `screen.go_to("nav-…")` 找它。

## 加一個 e2e 流程
在 `e2e/flows/` 加一個檔案，再列進 `e2e/flows/main.rs` 的 `FLOWS`。流程從中文、淺色和空的設定資料夾開始，至少要截一張圖。用畫面上的文字找東西：`button("打招呼")`、`nav("設定")`、`choice("深色").chosen()`；直接寫 `"你好，小明！"` 是不管角色。要被找到的文字在 app 裡用 `Label`。等待都由執行器做，流程不用 sleep。複製貼上寫在 UI 測試，因為隱形桌面和你共用剪貼簿。
