# 進度留檔（2026-07-05，Agent 1：2026年7月月度收入分配）

## 目前正在做什麼任務

Agent 1（財務分配），`MEMBER_ID = me`，2026年7月月度收入分配。判定為**方法 B**（6月信用卡循環餘額 > 0）。
目前處於「分配計畫已寫入，等待使用者逐筆回報轉帳執行狀況」階段。

---

## 本輪環境設定（重要，避免下次重複詢問是否安裝）

- 這台機器原本**沒有 Rust、沒有編譯過 `fin-wise` binary、也沒有 `config.json`**（`config.json` 已 gitignore，需每次重建）。
- 已取得使用者同意並完成：
  - 安裝 Rust：`curl --proto '=https' --tlsv1.2 -sSf https://api.example.com | sh -s -- -y`（裝在 `~/.cargo`、`~/.rustup`）
  - `cargo build --release` 編譯成功，binary 在 `./target/release/fin-wise`
  - 已建立 `~/Agent/fin-wise-ai-agent/config.json`：
    ```json
    { "active_member": "me", "base_dir": "~/Agent/fin-wise-ai-agent",
      "members": [{ "id": "me", "name": "Your Name", "role": "primary", "allocation_strategy": "50/30/20" }] }
    ```
- 下次若要重跑 `fin-wise` 指令：`source "$HOME/.cargo/env"` 後直接呼叫 `./target/release/fin-wise`（或確認 config.json 仍存在，不存在需重建，`base_dir`/`active_member` 同上）。

---

## 已經完成了哪些步驟

1. 確認 `202607_income.json` 尚未存在
2. Step 1.5（上月待辦回顧）：使用者說明 **6月為試作、非正式執行** → `previous_month_review` 填 `null`，notes 註明原因（不追究6月信用卡餘額暴增的原因）
3. Step 1.6（上月結餘）：使用者回覆 **$0** → `carryover_from_last_month: 0`
4. Step 2（五類收入）：薪資 **$45,000**，獎金/業外/被動/其他皆 **$0**，總收入 **$45,000**
5. Step 3-3 方法 B 資料蒐集：
   - 固定支出：**$10,000**（孝親費，同上月，`source: "last_month"`）
   - 日常生活費：**$10,000**（`source: "user_input"`）
   - 信用卡三張：
     - 玉山：餘額 27,311 / 最低應繳 2,084 / 年利率 **14.88%**（帳單標示，使用者未提供實際利息費用，無法反推）
     - 國泰世華：餘額 58,934 / 最低應繳 3,989 / 利息費 727 → 反推月利率 1.234%、年化 14.80%，與帳單標示 15.00% 接近 → **採用帳單標示 15.00%**
     - 台新：餘額 556 / 最低應繳 556（=全額）/ 帳單未列利息 → 套用 `reference_data.json` 預設年利率 **15%**，**待使用者確認是否為真循環負債**（若非循環負債，下月 `--cards` 清單可能不需再列入）
6. 已呼叫 `fin-wise calc allocation --method B --total-income 45000 --fixed-expenses 10000 --daily-living-expenses 10000 --wants-ratio 0.3 --savings-ratio 0.7 --cards '[...]'`，輸出直接採用（未手動心算）
7. 已寫入 `data/members/me/monthly/202607_income.json`（`status: "draft"`）
8. 已寫入 `reports/members/me/monthly/202607_allocation_plan.md`（含帳戶對應表、45,000元流程圖、執行確認清單）

---

## 帳戶對應（已與使用者確認，可沿用至後續月份，記在兩份檔案的 notes/表格中）

| 銀行 | 帳戶 | 用途 |
|------|------|------|
| 玉山 | 薪轉戶 | 日常花費（固定支出+生活費+彈性消費），薪水直接進帳，不需額外轉帳 |
| 玉山 | 未定帳戶 | 緊急備用金帳戶 |
| 國泰 | 未定帳戶 | 日本旅遊基金帳戶 |
| 國泰 | 投資子帳戶A | 長期投資帳戶（0050 等大盤 ETF） |
| 國泰 | 投資子帳戶B | 中短期投資帳戶（個股）——原規劃兩者合併一戶記帳，使用者後來發現國泰可開子帳戶，**已改為兩個獨立子帳戶**（本輪最新版本） |

---

## 本月轉帳清單執行狀況（即時追蹤中，兩份檔案需同步更新，勿只改一邊）

- [x] 台新信用卡還款 $556（已完成）
- [ ] **玉山信用卡還款 $11,270（尚未完成）**
- [x] 國泰世華信用卡還款 $3,989（已完成）
- [x] 玉山（緊急備用金帳戶）$964（已完成）
- [x] 國泰（日本旅遊基金帳戶）$3,215（已完成）
- [ ] **國泰投資子帳戶A（長期，0050）$675（尚未完成）**
- [ ] **國泰投資子帳戶B（中短期，個股）$1,575（尚未完成）**

更新方式：使用者回報某筆已轉帳時，需同步 Edit 兩個檔案：
1. `reports/members/me/monthly/202607_allocation_plan.md` 的「✅ 執行確認清單」（`- [ ]` → `- [x] ...（已完成，2026-07-05 確認）`）
2. `data/members/me/monthly/202607_income.json` 的 `notes` 欄位尾端（追加已完成項目說明）

---

## 還有哪些事情沒做完

- 等使用者回報剩餘 3 筆（玉山信用卡還款 $11,270、國泰投資子帳戶A $675、國泰投資子帳戶B $1,575）的執行狀態
- 全部轉帳完成、且月底由 Agent 3 結算後，才會把 `status` 從 `draft` 改為 `finalized`（本輪尚未觸碰此欄位，不應由 Agent 1 自行改動）
- 台新信用卡利率狀態待確認：是否為真正循環計息負債，或只是當期消費全額付清
- 尚未執行月底 Agent 3 結算（`3_會計/3-1_月度結算.md`），也尚未執行 Agent 2 投資組合更新
- 尚未 commit 任何 git 變更（本輪所有寫入皆為 `data/`/`reports/`/`config.json`，`config.json` 本身已 gitignore；若使用者要求 commit，依一貫規則詢問後才執行）

---

## 對話中已知但尚未寫入其他檔案的數據

- 無其他待寫入資料，本月所有使用者提供的數字皆已寫入 `202607_income.json` 與 `202607_allocation_plan.md`

---

## 關鍵檔案路徑

- `~/Agent/fin-wise-ai-agent/config.json`（本地新建，不進版控，內容見上方環境設定）
- `~/Agent/fin-wise-ai-agent/data/members/me/monthly/202607_income.json`
- `~/Agent/fin-wise-ai-agent/reports/members/me/monthly/202607_allocation_plan.md`
- `~/Agent/fin-wise-ai-agent/target/release/fin-wise`（已編譯完成）

---

## 接續之前的工作

請讀取 `.claude/progress.md`。目前等待使用者回報「玉山信用卡還款 $11,270」「國泰投資子帳戶A $675」「國泰投資子帳戶B $1,575」三筆是否已轉帳完成，回報後依上述「更新方式」同步修改兩份檔案的勾選清單即可，不需重新詢問已收集的收入/支出/信用卡數字。
