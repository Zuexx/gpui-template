# TEMPLATE（只給範本自己，不會複製到新專案）

## 用途
所有 GPUI 專案的起點。skills 不在範本裡，由 Home 提供。不含打包、發版與自動更新。

## 開新專案
產生器在計畫的 PR 5（`tools/new-project`），還沒做。

## 怎麼維護
- 通用的改進先在範本做、驗收、合併，再讓已開的專案各自開 PR 跟進。
- 範本裡一律用 `gpui-template` 系列的真實名稱，不用 `{{佔位}}`。
- 升級 gpui-kit：手動開 PR，同一個 PR 更新 Rust 版本（需要時），並重抄 Home 的 `gpui-kit`、`gpui-kit-design-guides` 兩個 skill。

## 驗收紀錄
（還沒有）
