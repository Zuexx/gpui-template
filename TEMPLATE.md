# TEMPLATE（只給範本自己，不會複製到新專案）

## 用途
所有 GPUI 專案的起點。skills 不在範本裡，由 Home 提供。不含打包、發版與自動更新。

## 開新專案
在範本的資料夾裡執行：

```
cargo run -p new-project -- <目標資料夾> --name "<顯示名稱>" [--id <identifier>]
```

例如 `cargo run -p new-project -- ../demo-app --name "Demo App"`。

- 目標資料夾的名稱就是專案名稱（套件、執行檔、log 資料夾）：全部小寫、開頭是字母，只能用 a-z、0-9 和 `-`。和依賴、範本裡的執行檔（例如 `fake-app`）、Rust 關鍵字或內建 crate 同名時會停止。
- 顯示名稱用在視窗標題和文件，可以是中文，不能有 `"`、`\`、換行和看不見的字元。
- `--id` 不給的話是 `dev.zuexx.<專案名稱去掉 ->`，設定檔和 log 的資料夾用它當名稱。
- 只帶範本最後一次提交的內容，沒提交的改動不會帶過去。目標資料夾已經有東西就停止，什麼都不動。
- 新專案從版號 `0.1.0-beta.0`、空白的 `PLAN.md` 和 `HANDOFF.md` 開始，已經 `git init` 並提交。GitHub 的 repo 和分支保護要自己建。
- 不會帶過去的：這份文件、產生器、範本的規格、計畫和小樣（列在 `tools/new-project/src/files.rs`）。新專案的 `PLAN.md`、`HANDOFF.md` 放在 `tools/new-project/blank/`；兩份 `PLAN.md` 的「開發規則」不一樣時測試會失敗。

## 怎麼維護
- 通用的改進先在範本做、驗收、合併，再讓已開的專案各自開 PR 跟進。
- 範本裡一律用 `gpui-template` 系列的真實名稱，不用 `{{佔位}}`。
- 程式裡的 crate 名稱固定是 `app` 和 `app_core`（兩個 `Cargo.toml` 的 `[lib]`），不跟專案名稱走。不然專案名稱會變成 `use` 裡的識別字，和依賴、模組或保留字同名時編不過。
- 升級 gpui-kit：手動開 PR，同一個 PR 更新 Rust 版本（需要時），並重抄 Home 的 `gpui-kit`、`gpui-kit-design-guides` 兩個 skill。

## 驗收紀錄
- 2026-12-26（Windows，`3dc84a6`）：`cargo run -p new-project -- <暫存資料夾>/zebra-app --name "小鎮 Zebra"`，5.6 秒。新專案裡 `cargo xtask check` 全過（127 個測試通過、1 個略過），`cargo xtask e2e` 五個流程全過，看過打招呼（中文、淺色）和設定（英文、深色）的截圖，`cargo xtask deny` 過。找不到四個舊名稱，跑完 `git status` 乾淨。驗完刪掉。macOS 只有 CI 跑產生器的測試，沒有在新專案裡跑過 `check` 和 `e2e`。
