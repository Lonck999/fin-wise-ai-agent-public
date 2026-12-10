# CLAUDE.md

## 專案簡介

個人全方位財務管理 AI Agent 系統，採**四職能並行架構**（非一次性管線）。系統設計為長期財務管理夥伴，各 Agent 共享同一本地資料庫，持續累積財務記錄。

四個職能 Agent：
1. **財務分配**（每月 5 號定期觸發）：詢問當月收入、計算各桶分配
2. **投資**（隨時可用）：追蹤投資組合、檢視保險保障
3. **會計**（月底/季底）：產生損益表、資產負債表、現金流量表
4. **規劃**（季度/年度/重大決策前）：訂製短中長期財務目標，追蹤進度

**技術棧：** Rust（`fin-wise` CLI binary）
**資料格式：** JSON（`serde_json`）
**日期處理：** `chrono` crate
**參考數據：** `reference_data.json`（台灣稅率、費率、基準值）

完整架構見 [architecture.md](architecture.md)；各 Agent 角色與讀寫權限見 [agent_roles_design.md](agent_roles_design.md)。

## Setup

```bash
# 安裝 Rust（若尚未安裝）
curl --proto '=https' --tlsv1.2 -sSf https://api.example.com | sh

# 編譯 CLI 工具
cargo build --release

# 初次設定：產生 config.json
./target/release/fin-wise setup
```

## 目錄結構

| 路徑 | 用途 |
|------|------|
| `0_初始化/` | Agent 0 首次建立指令（只執行一次） |
| `1_分配/` | Agent 1 財務分配指令 |
| `2_投資/` | Agent 2 投資指令 |
| `3_會計/` | Agent 3 會計指令 |
| `4_規劃/` | Agent 4 規劃指令 |
| `data/members/{id}/monthly/` | 月度收入記錄（`{YYYYMM}_income.json`） |
| `data/members/{id}/portfolio/` | 投資組合快照（`{YYYYMM}_snapshot.json`） |
| `data/members/{id}/insurance/` | 保單清單（`policies.json`，可異動） |
| `data/members/{id}/goals/` | 財務目標與進度（`{goal_id}.json`） |
| `reports/members/{id}/monthly/` | 個人月報（損益表、資產負債表、現金流量表） |
| `reports/members/{id}/quarterly/` | 個人季報與規劃書 |
| `reports/annual/` | 年報（共用） |
| `data/family/goals/` | 家庭共同目標（預留，未來擴充） |
| `reports/family/quarterly/` | 家庭季報（預留，未來擴充） |
| `src/` | Rust 原始碼 |
| `reference_data.json` | 台灣金融基礎參考數據 |

## 高頻 Gotcha（執行前必讀）

1. **`{BASE_DIR}` 一律從 `config.json` 的 `base_dir` 欄位取得**，不得寫死路徑
2. **`{MEMBER_ID}` 一律從 `config.json` 的 `active_member` 欄位取得**；個人資料路徑為 `{BASE_DIR}/data/members/{MEMBER_ID}/`，個人報表路徑為 `{BASE_DIR}/reports/members/{MEMBER_ID}/`
   - `config.json` 目前未設定 `members[].allocation`/`allocation_strategy` 欄位；Agent 1 彈性餘額分配依據為 `fin-wise calc allocation` 的 `--wants-ratio`/`--savings-ratio`（預設 0.3/0.7，正規化後即為 30:70），如使用者要求調整比例，呼叫指令時加上對應參數即可（細節見 [02-data-contracts.md](.claude/rules/02-data-contracts.md) 方法 A/B 說明）
3. **所有金額預設新台幣（TWD）**；境外資產明確標注幣別（USD 等），轉換時附匯率與日期
4. **執行前先查 `reference_data.json`** 取得最新稅率、費率；不得從記憶中假設法規數值
5. **所有試算必須附假設條件**（通膨率、預期報酬率、年限）
6. **讀寫邊界嚴格遵守**（見 [agent_roles_design.md](agent_roles_design.md) 讀寫權限表）——Agent 1 不寫支出、Agent 3 不改原始記錄
7. **歷史資料不可刪改**：`data/members/{MEMBER_ID}/monthly/` 的已完成月份 JSON 為唯讀，若有錯誤須建立更正記錄而非覆蓋

## 長對話留檔規範（避免中途被截斷、確保可接續）

當 Claude 自估對話已消耗約 **60–65%** 的 context / token 容量時（兩個條件只要符合其一的估算），完成當下階段任務後，依序執行：

1. 依 [留檔範本.md](留檔範本.md) 的「整理目前進度」格式，**直接呼叫 Write 工具寫入 `.claude/progress.md`**，不需等使用者指示
2. 寫入完成後暫停，提醒使用者執行 `/clear`，並告知可依 [留檔範本.md](留檔範本.md) 的「繼續之前的工作」接續

**估算原則**：60–65% 寧可抓保守，因為寫檔比被截斷的代價小得多。Claude 無法精確讀出即時百分比，需依對話長度／工具呼叫量／已產出內容多寡自行估算。若錯過 60–65% 的時機，最遲在估算達到 **90%** 時必須執行同樣流程，不得讓對話因爆量被迫中斷在工作到一半的狀態。

## 共用工具（Rust CLI）

```bash
# 財務試算
./target/release/fin-wise calc compound --principal 1000000 --rate 0.06 --years 20
./target/release/fin-wise calc retirement --current-age 35 --target-age 60 --monthly-need 50000
./target/release/fin-wise calc insurance --annual-income 960000 --dependents 2 --liabilities 5000000

# 月度收入分配試算（Agent 1 專用，方法 A/B、雪球法、savings 15/50/35 拆分，保證精確對帳）
./target/release/fin-wise calc allocation --method A --total-income 50000 --fixed-expenses 10000 --daily-living-expenses 15000
./target/release/fin-wise calc allocation --method B --total-income 50000 --fixed-expenses 10000 --daily-living-expenses 15000 \
  --cards '[{"bank":"國泰","unpaid_balance":52075,"min_payment":5200},{"bank":"玉山","unpaid_balance":11706,"min_payment":1200}]'

# 查詢參考數據
./target/release/fin-wise ref tax --year 2024
./target/release/fin-wise ref benchmarks
./target/release/fin-wise ref labor-insurance

# 資料查詢
./target/release/fin-wise data monthly --month 2025-01
./target/release/fin-wise data portfolio --latest
./target/release/fin-wise data networth --history
```

## 規則

`.claude/rules/` 下所有規則 Claude 必須遵守：
- `00-guardrails.md` — 安全紅線（資料真實性、財務建議分寸、個資保護）
- `01-agent-roles-and-boundaries.md` — 四職能 Agent 角色定位與讀寫邊界
- `02-data-contracts.md` — JSON 資料合約（各 Agent 輸入/輸出格式）
- `03-financial-conventions.md` — 幣別、利率、期間表示慣例
- `04-recurring-workflows.md` — 定期觸發規則（月 5 號、月底、季底）
- `05-output-and-reporting.md` — 報表必含章節與格式規範
