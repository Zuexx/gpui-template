# gpui-template：純 Rust 的桌面 app 範本（2026-12-25）

日期：2026-12-25。grill-me session（Opus）。狀態：**user 已確認（2026-12-25）**。新 repo 建好後，這份規格和 `design/gpui-template-demo.html` 搬進 `gpui-template`。

標「我的決定」的是 agent 定的，其他是 user 2026-12-25 選的。

## 為什麼做
- user 要一個像 `tauri-template` 的起點，但前後端都是純 Rust，UI 用 GPUI，不用 WebView、React、TypeScript。
- 所有 PR 都由 agent 自己驗、自己合。`tauri-template` 的 e2e 靠網頁技術，GPUI 用不了，所以新範本要有自己的驗證方式，而且從第一天就有。

## 目標
1. 用一個指令開出新專案，馬上能跑、能測、CI 全過。
2. agent 能自己操作真的視窗、截圖，本機和 CI 都可以。
3. GPUI 常見的錯誤寫法由編譯器或 clippy 擋下，不靠審查。
4. 只要有 Rust 就能開發，不需要 Node。

## 查證過的事實（2026-12-25，Windows 11）
- GPUI 在 2026-12-09 獨立成 `zed-industries/gpui`，crates.io 有 0.3.0，Apache-2.0。還沒到 1.0，每版都可能改壞 API。
- `gpui-kit` 1.1.0（`longbridge/gpui-kit`，Apache-2.0）鎖定 GPUI 0.3.0，內建 zh-TW 字串。它承諾 1.x 不改壞自己的 API，但 GPUI 的改動會跟著 minor 版進來。
- GPUI 0.3.0 需要 Rust 1.100 以上。實測用 1.101.0。
- driver：輸入中文、點按鈕、切深色、截圖都成功，整段 1.5 秒。不開視窗的 UI 測試成功，0.02 秒。
- GPUI 0.3.0 在 Windows 上，`cargo test` 不能截圖（沒有 headless 渲染，GPUI 的 main 分支才有）。Windows 的截圖只能靠 driver 開真的視窗。
- Windows 背景執行：把 app 開在另一個隱形的 Windows 桌面（`CreateDesktop`），輸入、點擊、改大小、截圖都正常。過程中 user 的桌面沒有出現視窗，前景也沒被搶走。改用 `show: false` 隱藏視窗也能跑，但視窗大小會不對，所以不採用。
- 編譯：第一次約 1 分鐘，改一行約 4 秒，release 約 80 秒。release 的 exe 是 35 MB，含兩個字型共 11.5 MB。
- cargo-deny 用 `tauri-template` 的設定：來源和漏洞都過，授權要多允許 `0BSD`、`BSL-1.0`。
- 預設字型的中文逗號、頓號偏左下；內嵌 Noto Sans TC 後正常。
- **還沒驗證**：Mac、GitHub Actions 能不能開視窗截圖、真的輸入法。

## 預設
- 名稱：資料夾和 repo 都叫 `gpui-template`，遠端 `Zuexx/gpui-template`，公開。
- 平台：Windows、Mac。不管 Linux。
- 元件庫：`gpui-kit`，鎖死 `=1.1.0`。升級一律手動開 PR，同一個 PR 更新 Rust 版本（需要時），並重抄 Home 的兩個 skill。
- Rust：`rust-toolchain.toml` 鎖 1.101.0，含 clippy、rustfmt。
- 字型：內嵌 Noto Sans TC 的 Medium、Bold，附上授權檔。內文 500、粗體 700。

## 行為

### 專案結構
| 位置 | 內容 |
|---|---|
| `crates/core` | 邏輯、資料、錯誤、設定檔、中英切換。`Cargo.toml` 不能有 GPUI，也不能有 `gpui-kit` |
| `crates/app` | 畫面、視窗、啟動、字型、主題、log |
| `e2e` | e2e 執行器和 `flows/` |
| `xtask` | `cargo xtask <指令>` |
| `tools/new-project` | 產生器，不會複製到新專案（我的決定） |

`core` 用到 GPUI 就編譯不過，這是前後端分層唯一的防線，不另寫 lint。另加一個測試，確認 `core` 的依賴樹裡沒有 `gpui`，擋住有人直接把它加進 `Cargo.toml`（我的決定）。

### 示範頁（小樣 B）
- 標題列、側邊欄、內容區。側邊欄有「打招呼」和「設定」兩頁。
- 打招呼：輸入名字、按按鈕，顯示「你好，小明！」和打過幾次。名字是空的就顯示錯誤。
- 設定：語言（跟系統、中文、English）、外觀（跟系統、淺色、深色）。選了立刻生效，並存進系統設定資料夾裡的一個 JSON 檔，下次打開照舊。
- 設定檔壞掉或讀不到時用預設值，寫一筆 log，不能當掉（我的決定）。
- 切換語言時，`gpui-kit` 自己的字串也一起換。

### 中英切換
- 文字用 `tr!("中文", "English")`、`trf!`，中英寫在一起，少一種就編譯不過。
- `cargo xtask lint` 檢查沒有包在 `tr!`、`trf!` 裡的中文字串，測試除外。

### 檢查
- clippy，全部當成錯誤：

| 擋什麼 | 改用 |
|---|---|
| `gpui::App::open_window` | `gpui_kit::open_window`，不然 driver 看不到視窗 |
| `div` 上直接 `on_click`（`gpui::StatefulInteractiveElement::on_click`） | `Button` 等元件，才有鍵盤操作和焦點 |
| 寫死顏色（`gpui::rgb`、`rgba`、`hsla`） | `cx.theme()` |
| `std::thread::sleep` | GPUI 的計時器 |
| `gpui::Task::detach` | 會失敗的工作用 `detach_and_log_err`；不會失敗的把 `Task` 存在畫面的 struct 裡 |
| `use gpui_kit::*`（`clippy::wildcard_imports`） | 一個一個 import；`prelude::*` 可以 |
| `unwrap`（測試除外） | 處理錯誤 |

- 唯一的例外是定義主題顏色的那個檔案。其他檔案寫 `allow`、`expect` 關掉規則，`cargo xtask lint` 要報錯（我的決定）。
- 不寫註解：規則和 Home 的 `rust-comments.ts` 一樣，允許 `// SAFETY:`、`// EXTERNAL(<網址>):`、`@generated` 檔頭。用 Rust 寫在 `xtask`，沒有凍結檔，從 0 個違規開始。
- 每條錯誤訊息都寫明根本原因怎麼修。
- 這些檢查先以範本為準，不從 Home 的 `lint/sync.ts` 同步。出現第二個 GPUI 專案時再搬到 Home。
- 指令（我的決定）：
  - `cargo xtask check`：格式、lint、clippy、測試。pre-commit 跑這個。
  - `cargo xtask lint`：只跑註解、中文字串、關規則這三項。
  - `cargo xtask e2e [流程]`、`cargo xtask deny`。
  - 任何 `xtask` 指令第一次執行時，自動把 git 的 `core.hooksPath` 設成 `.githooks`。

### 驗證
兩層都列入 CI 必要檢查：
1. **UI 測試**：`cargo test`，不開視窗，用真的點擊和輸入操作畫面，再檢查狀態。每個功能都要寫。
2. **e2e**：開真的 app，用 driver 跑 `e2e/flows/`，每個流程至少截一張圖。CI 上傳截圖。截圖給人和 agent 看，不做逐像素比對。

e2e 的規則：
- 流程用 Rust 寫，例如 `app.click("打招呼")`、`app.wait_for("你好，小明！")`。driver 的文字指令只出現在執行器裡，因為官方說它隨時會改。
- 等待由執行器處理，逾時就報錯，並附上當下畫面的截圖。流程裡不能寫 sleep，由上面的 clippy 規則擋。
- 每次執行用獨立的暫存設定資料夾，不動 user 的設定。
- **不打斷 user（user 2026-12-25）**：本機跑 e2e 時，視窗不能出現在 user 的桌面，也不能搶走鍵盤焦點。
  - Windows：執行器建一個隱形桌面，把 app 開在裡面，跑完關掉。這是唯一的執行方式，CI 也一樣，流程不能自己開 app。
  - Mac：用 driver 內建的背景模式，不設 `GPUI_KIT_DRIVER_FOREGROUND`。
  - 執行器每次都檢查：app 的視窗出現在 user 的桌面，或變成前景視窗，就判失敗。
  - 隱形桌面和 user 共用剪貼簿，所以 e2e 流程不測複製貼上，改在 UI 測試裡測（測試平台有自己的剪貼簿）。執行器不提供複製、剪下、貼上的按鍵（我的決定）。
  - agent 要看畫面時一樣用 e2e 截圖，不直接 `cargo run` 開視窗。
- `driver` 是另外開的 feature。release 版開了它就編譯不過（`compile_error!`），CI 要驗這件事（我的決定，和 `tauri-template` 的 bridge 一樣）。
- 要能被找到的文字（例如打招呼的結果）要有無障礙的角色和名稱，driver 才看得到。

範本的流程：打招呼、切換語言、切換外觀、重開後設定還在。

driver 測不到輸入法、原生選單、檔案對話框，這些列進手動驗收清單。

### log 和 panic
和 `tauri-template` 一樣：開發時 `debug` 以上輸出到終端機；正式版 `info` 以上寫進系統 log 資料夾，單檔最多 5 MB，留 2 個舊檔。panic 時先把訊息和 backtrace 寫進 log 再結束。內容一律英文。用哪個套件由計畫決定。

### CI
- 必要檢查：`test (windows-latest)`、`e2e (windows-latest)`、`macos`、`deny`。main 開分支保護，管理員也一樣。
- macOS 跑 `macos-26-intel`，由把關 job `macos` 決定能不能合併：通過就過；排不到機器（一步都沒跑）也過，但留警告；其他情況擋。和 `tauri-template` 一樣，因為 `macos-latest` 常排不到機器。GitHub 預計 2027 秋停掉 Intel 的 macOS 機器，到時改回 `macos-latest`，把關裡的 job 名稱一起改。
- `deny`：授權、禁用套件、來源只准 crates.io。授權清單比 `tauri-template` 多 `0BSD`、`BSL-1.0`。
- 漏洞檢查每週跑一次，`Cargo.lock` 改動時也跑，失敗就開或更新 issue，不列入必要檢查。

### new-project
- `cargo run -p new-project -- <目標資料夾> --name "<顯示名稱>" [--id <identifier>]`。
- 規則照 `tauri-template`：只複製已提交的內容、目標不是空的就停止、換掉所有範本名稱、版號歸 `0.1.0-beta.0`、`git init` 並提交。
- 新專案帶著全部檢查和 e2e。

### Home 要改的
- `.claude/skills/`：原封不動抄 `gpui-kit`、`gpui-kit-design-guides`，來源是 `longbridge/gpui-kit` 的 `v1.1.0` tag，附授權，不改寫。
- Stop hook：session 動到 GPUI repo 的 `.rs` 檔時，結束前跑 `cargo xtask lint`。clippy 比較慢，留給 pre-commit 和 CI（我的決定）。
- `AGENTS.md` 的「Other Repos」加 pointer；`docs/coding-standards.md` 加 GPUI 的規則；`docs/workflow.md` 的實測一節補上 GPUI 專案怎麼跑。

## 做的順序
1. 骨架：建 repo、兩個 crate、示範頁、字型、中英切換、設定檔、UI 測試、CI 的 `test`。Home 的兩個 skill 同時先進去，實作時就用得到（我的決定）。
2. e2e：執行器、流程、CI 的 `e2e`。**第一步先確認 GitHub 的 Windows（隱形桌面）、Mac 都能開視窗截圖**。做不到就停下來，回來跟 user 改「驗證」這一節。
3. 檢查：clippy 規則、註解、中文字串、cargo-deny、漏洞排程、pre-commit。
4. log 和 panic。
5. new-project，加上 Home 的 pointer、Stop hook、文件。

## 不做
- 安裝檔打包、發版、自動更新、程式碼簽章。範本只產出執行檔，之後有專案要發版再做。
- CSP、tauri-specta、bridge：沒有網頁，用不到。
- Linux、WebAssembly、手機。
- `gpui-fast`（另一個渲染後端）、`gpui-shell`（JavaScript 擴充）。
- 逐像素比對截圖。
- 改動 `tauri-template` 或把現有專案搬到 GPUI。

## 反目標
- release 版帶著 driver：任何同一個使用者的程式都能操控 app。
- 必要檢查偶發失敗。e2e 同一個 commit 重跑結果不同，就要找原因修掉。
- `core` 摻進 GPUI。
- 本機跑 e2e 時打斷 user：跳出視窗、搶走焦點、改掉剪貼簿。
- 為了過檢查而關規則。
- 需要 Node 才能開發或跑 CI。
- 新專案留著 `gpui-template` 的名稱。

## 怎麼驗
- 每個 PR：CI 全過；故意改壞一次，確認 CI 變紅，改回來變綠，附 run 連結。
- 要植入的錯誤：

| PR | 改壞什麼 | 要看到什麼 |
|---|---|---|
| 1 | 打招呼不更新畫面；`core` 加上 `gpui-kit` | UI 測試失敗；依賴測試失敗 |
| 2 | 設定不存檔；release 版開 `driver`；app 改開在一般桌面 | e2e 失敗並附截圖；編譯失敗；執行器判失敗（在 CI 上試，不在 user 的電腦上試） |
| 3 | 表格裡每種寫法各一個；一行註解；一句沒翻譯的中文；一個 GPL 套件 | 對應的檢查失敗 |
| 4 | 拿掉 panic hook | log 測試失敗 |
| 5 | 漏換一個名稱 | new-project 測試失敗 |

- new-project：產生一個測試專案，`cargo xtask check`、`cargo xtask e2e`、`cargo xtask deny` 全過，找不到舊名稱，驗完刪掉。
- 截圖：示範頁中英、深淺色，兩個平台都要，放進 PR。
- 等 user（累積到最後一次做）：
  - Windows 用注音、Mac 用注音各打一次名字，看選字窗的位置和送出的字。
  - 選字到一半點別的地方，看組字有沒有結束。gpui-kit 有一個還沒修的 Windows 問題（longbridge/gpui-kit#4181）。

## 已知風險
- **CI 開不了視窗**：第 2 個 PR 一開始就驗，不行就改規格。
- **GPUI 改版會改壞程式**：版本鎖死，升級時靠 UI 測試和 e2e 擋。
- **依賴 `gpui-kit` 一家**：它幾乎每週出版。`core` 不碰 UI，最壞的情況只要換掉 `app`。
- **Mac 的背景模式還沒實測**：第 2 個 PR 一起驗。會打斷 user 的話，本機就不跑 Mac 的 e2e，只在 CI 跑。
