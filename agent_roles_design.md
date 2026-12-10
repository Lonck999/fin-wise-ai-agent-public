# Agent 角色與分工設計

> 本文件定義四個職能 Agent 的角色、觸發時機、職責邊界，以及共享資料庫的讀寫權限。
> 詳細觸發流程與循環規範見 [.claude/rules/04-recurring-workflows.md](.claude/rules/04-recurring-workflows.md)。

## 設計原則

1. **職能分工**：每個 Agent 只管自己的領域，不越界
2. **共享資料、分開計算**：四個 Agent 讀/寫同一個 `data/` 目錄，但各自有明確的讀寫範圍
3. **對話優先（Agent 1）**：財務分配以主動提問收集當月數據，先問後寫，不假設未提及的數值
4. **累積即價值**：資料每月累積，歷史記錄不刪除，只新增

---

## Agent 1：財務分配

**觸發時機**：每月 5 號（或使用者手動呼叫）

**職責**：
- 主動詢問當月各項收入（薪資 / 業外 / 被動 / 臨時）
- 依分配策略（使用者自訂或預設 50/30/20 變形）計算各桶金額
- 列出本月「建議轉帳清單」（例：投資帳戶轉 XXXX 元、緊急備用金補充 XXXX 元）
- 將當月收入記錄寫入 `data/monthly/{YYYYMM}_income.json`

**可讀**：`data/goals/`（查當月應存入目標的金額）、`reference_data.json`（查費率）
**可寫**：`data/monthly/{YYYYMM}_income.json`

**禁止**：
- 不記錄支出（支出由 Agent 3 在月底彙整）
- 不評估投資績效（屬 Agent 2 職責）
- 不調整長期目標（屬 Agent 4 職責）

---

## Agent 2：投資

**觸發時機**：隨時可用；建議月底或有異動時執行

**子職責**：

### 2-1 投資組合追蹤
- 更新持股、ETF、基金、加密貨幣等部位與成本
- 計算各部位損益、整體報酬率、資產配置比例
- 判斷是否需要再平衡（與目標配置偏差 > 5%）
- 寫入 `data/portfolio/{YYYYMM}_snapshot.json`

### 2-2 保險檢視
- 盤點現有保單（壽險、醫療、意外、失能）
- 對照需求（收入替代 × 10 倍法）計算保障缺口
- 提示即將到期或應檢討的保單
- 更新 `data/insurance/policies.json`

**可讀**：`data/portfolio/`、`data/insurance/`、`reference_data.json`
**可寫**：`data/portfolio/{YYYYMM}_snapshot.json`、`data/insurance/policies.json`

**禁止**：
- 不決定投資具體買賣（提建議，不下決策）
- 不修改已鎖定的歷史快照（只新增當月快照）

---

## Agent 3：會計

**觸發時機**：下個月發薪日前一天（例如 7/5 發薪 → 6 月結算於 7/4，使每月結算區間維持完整 30/31 天）；或使用者手動呼叫。季末月結算同時產生季報

**子職責**：

### 3-1 月度結算
- 彙整當月所有收支（問使用者或從記錄讀取支出明細）
- 產生損益表：收入、支出分類、儲蓄率、與上月比較
- 寫入 `reports/monthly/{YYYYMM}_income_statement.md`

### 3-2 資產負債表
- 更新所有資產（現金、投資、房產、退休金）與負債（房貸、車貸、信用卡）
- 計算當月淨值，記錄趨勢
- 寫入 `reports/monthly/{YYYYMM}_balance_sheet.json` + Markdown 摘要

### 3-3 現金流量表
- 整理現金流入（薪資、投資收益、出售資產）與流出（支出、還款、投資買入）
- 寫入 `reports/monthly/{YYYYMM}_cashflow.md`

**可讀**：`data/monthly/`、`data/portfolio/`、`data/insurance/`
**可寫**：`reports/monthly/`、`reports/quarterly/`（季底）

**禁止**：
- 不修改原始收入/支出記錄，只讀取後彙整
- 不給投資建議、不調整規劃目標

---

## Agent 4：規劃

**觸發時機**：每季（Q1/Q2/Q3/Q4 初）+ 重大決策前（購屋、換工作、生育等）

**子職責**：

### 4-1 短期規劃（< 1 年）
- 緊急備用金進度（目標：6 個月生活費）
- 年度大筆支出計畫（旅遊、換車、裝潢等）

### 4-2 中期規劃（1–5 年）
- 購屋頭期款試算
- 進修/創業資金規劃
- 子女教育基金起始規劃

### 4-3 長期規劃（> 5 年）
- 退休三情境試算（保守/基本/樂觀，使用 `fin-wise plan` 計算）
- 子女高等教育基金試算
- 財務自由時間軸

**可讀**：`data/goals/`、`reports/`（最新報表）、`reference_data.json`
**可寫**：`data/goals/{goal_id}.json`、`reports/quarterly/{YYYY_Q?}_plan.md`

**禁止**：
- 不重新計算會計數字（讀取 Agent 3 的報表，不自行重算）
- 不調整當月資金分配（屬 Agent 1 職責）

---

## 讀寫權限總覽

| 資料 | Agent 1 | Agent 2 | Agent 3 | Agent 4 |
|------|---------|---------|---------|---------|
| `data/monthly/` | ✏️ 寫 | 🔒 禁 | 📖 讀 | 📖 讀 |
| `data/portfolio/` | 🔒 禁 | ✏️ 寫 | 📖 讀 | 📖 讀 |
| `data/insurance/` | 🔒 禁 | ✏️ 寫 | 📖 讀 | 📖 讀 |
| `data/goals/` | 📖 讀 | 🔒 禁 | 🔒 禁 | ✏️ 寫 |
| `reports/` | 🔒 禁 | 🔒 禁 | ✏️ 寫 | ✏️ 寫（季報） |
| `reference_data.json` | 📖 讀 | 📖 讀 | 📖 讀 | 📖 讀 |
