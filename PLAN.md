# GPUI Template

用純 Rust 和 GPUI 快速開新桌面 app 的範本。

## 開發規則
共用的流程與規則（grill-me → pstack、TDD、worktree、PR、實測、不寫註解）見 Home（`../`）的 `docs/workflow.md` 和 `docs/coding-standards.md`。skills 在 Home 的 `.claude/skills/`，session 從 Home 開。這裡只寫本專案專屬的：
- 提交前：`cargo xtask check`（格式、lint、clippy、測試），pre-commit 會自動跑。只跑測試用 `cargo test --workspace --locked`。UI 測試不開視窗。
- 被規則擋下時照錯誤訊息改程式，不能寫 `allow`、`expect` 屬性關掉。規則列在 `README.md` 的「會被擋下的寫法」。
- 實測：`cargo xtask e2e [流程]`，截圖在 `e2e/out/<流程>/`，要親眼看過。macOS 的視窗會出現在畫面上，所以 Mac 只在 CI 跑，看 artifact `e2e-macos-26-intel`。
- 不在 user 的桌面直接 `cargo run`，會跳出視窗、搶走焦點。要看畫面就加流程截圖。
- GPUI 和 gpui-kit 的寫法對照 `~/.cargo/registry/src/` 裡鎖定版本的原始碼，不看 main 分支，也不憑記憶。
- 測試檔不能 `use gpui_kit::*`：會蓋掉 Rust 的 `#[test]`，編譯器只說 `recursion limit reached`。
- 範本自己的維護方式見 `TEMPLATE.md`。

## 技術路線
- Rust 1.101.0、`gpui-kit = "=1.1.0"`（內含 GPUI 0.3.0），版本鎖死，升級一律手動開 PR。
- `crates/core` 放邏輯，不能依賴 GPUI；`crates/app` 放畫面。
- 介面文字一律 `tr!("中文", "English")`、`trf!`，畫面再 `.to(cx.lang())`。
- 規格：`docs/specs/2026-12-25-gpui-template-design.md`；計畫：`docs/plans/2026-12-25-gpui-template.md`；小樣：`design/gpui-template-demo.html`（選 B）。

## 目前進度
- 2026-12-25 建 repo，規格和計畫從 Home 搬進來。
- 2026-12-25 骨架：`core`、示範頁（小樣 B）、中英切換、設定檔、不開視窗的 UI 測試、CI 的 `test`。
- 2026-12-25 e2e：執行器（Windows 開在隱形桌面）、四個流程、`cargo xtask e2e`、CI 的 `e2e`。GitHub 的 Windows、macOS 都開得了視窗、截得出圖。
- 2026-12-25 檢查：clippy 規則、`cargo xtask lint`／`check`／`deny`、pre-commit、CI 的 `deny`、每週查漏洞。
- 2026-12-25 log 和 panic：開發走 stderr，正式版寫系統 log 資料夾並輪替，panic 留 backtrace；e2e 加 `log` 流程。
- 2026-12-26 new-project：`tools/new-project` 從範本最後一次提交產生新專案，用法見 `TEMPLATE.md`。

## 下一階段
照計畫的 PR 5b，在 Home 開 PR：`AGENTS.md` 的 pointer、Stop hook 跑 `cargo xtask lint`、`docs/coding-standards.md` 和 `docs/workflow.md`。

## 手動驗收（等 user，累積到最後一次做）
- app 開著、外觀選「跟系統」時，切一次系統的淺色／深色，看 app 有沒有跟著變。視窗回報外觀之後的接線有測試，沒測到的是作業系統真的送出切換事件。
- Windows、Mac 各用注音打一次名字，看選字窗的位置和送出的字；選字到一半點別的地方，看組字有沒有結束（longbridge/gpui-kit#4181）。
