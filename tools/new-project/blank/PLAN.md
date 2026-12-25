# GPUI Template

（一句話：這個 app 做什麼，還沒定。）

## 開發規則
共用的流程與規則（grill-me → pstack、TDD、worktree、PR、實測、不寫註解）見 Home（`../`）的 `docs/workflow.md` 和 `docs/coding-standards.md`。skills 在 Home 的 `.claude/skills/`，session 從 Home 開。這裡只寫本專案專屬的：
- 提交前：`cargo xtask check`（格式、lint、clippy、測試），pre-commit 會自動跑。只跑測試用 `cargo test --workspace --locked`。UI 測試不開視窗。
- 被規則擋下時照錯誤訊息改程式，不能寫 `allow`、`expect` 屬性關掉。規則列在 `README.md` 的「會被擋下的寫法」。
- 實測：`cargo xtask e2e [流程]`，截圖在 `e2e/out/<流程>/`，要親眼看過。macOS 的視窗會出現在畫面上，所以 Mac 只在 CI 跑，看 artifact `e2e-macos-26-intel`。
- 不在 user 的桌面直接 `cargo run`，會跳出視窗、搶走焦點。要看畫面就加流程截圖。
- GPUI 和 gpui-kit 的寫法對照 `~/.cargo/registry/src/` 裡鎖定版本的原始碼，不看 main 分支，也不憑記憶。
- 測試檔不能 `use gpui_kit::*`：會蓋掉 Rust 的 `#[test]`，編譯器只說 `recursion limit reached`。

## 技術路線
- Rust 和 gpui-kit 的版本鎖死（`rust-toolchain.toml`、`Cargo.toml`），升級一律手動開 PR。
- `crates/core` 放邏輯，不能依賴 GPUI；`crates/app` 放畫面。
- 介面文字一律 `tr!("中文", "English")`、`trf!`，畫面再 `.to(cx.lang())`。

## 目前進度
（還沒開始，只有示範頁。）

## 下一階段
（還沒定。）

## 手動驗收（等 user，累積到最後一次做）
（還沒有。）
