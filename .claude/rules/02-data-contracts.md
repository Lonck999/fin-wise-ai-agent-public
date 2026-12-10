# Rule 02: 資料合約

每個 Agent 的輸出 JSON 結構視為合約，下游 Agent 依此結構讀取。**修改結構必須同步更新本文件**。

## Agent 1 輸出：`data/members/{MEMBER_ID}/monthly/{YYYYMM}_income.json`

> **計算來源**（自 2026-07 起）：`disposable_income`、`discretionary_balance`、`debt_payment`、`buckets`（含 `wants`/`savings.breakdown`）、`wants_overflow`、`transfer_list` 等欄位皆由 `fin-wise calc allocation`（見 [1_分配/1_月度收入分配.md](../../1_分配/1_月度收入分配.md) Step A-2/B-2）計算後直接採用，Agent 1 不得手動心算或調整這些欄位的數值。

```json
{
  "month": "2025-01",
  "recorded_at": "2025-01-05",
  "status": "draft | finalized",
  "previous_month_review": {
    "month": "2024-12",
    "items": [
      {
        "destination": "投資帳戶",
        "planned_amount": 12400,
        "executed": "yes | partial | no",
        "actual_amount": 12400,
        "reason_if_not": "string | null"
      }
    ],
    "summary_note": "string | null"
  },
  "income": {
    "salary": 80000,
    "bonus": 0,
    "side_income": 5000,
    "passive_income": {
      "dividends": 2000,
      "rental": 0,
      "other": 0
    },
    "other": 0,
    "carryover_from_last_month": 0,
    "total": 87000
  },
  "allocation": {
    "method": "A | B",
    "strategy": "50/30/20",
    "fixed_expenses": null,
    "disposable_income": null,
    "debt_payment": null,
    "buckets": {
      "needs": { "pct": 0.50, "amount": 43500, "description": "固定必要支出" },
      "wants": { "pct": 0.30, "amount": 26100, "description": "彈性消費" },
      "savings": {
        "pct": 0.20,
        "amount": 17400,
        "description": "儲蓄/投資",
        "breakdown": {
          "emergency_fund": 2610,
          "short_term_goal": 8700,
          "long_term_investment": 1827,
          "mid_short_investment": 4263
        }
      }
    },
    "transfer_list": [
      { "destination": "緊急備用金帳戶", "amount": 2610, "reason": "savings 桶 15%，目標未達，補充中" },
      { "destination": "日本旅遊基金帳戶", "amount": 8700, "reason": "savings 桶 50%，短期目標未達標" },
      { "destination": "長期投資帳戶", "amount": 1827, "reason": "savings 桶 35% 中的 30%，長期 ETF（如 0050）" },
      { "destination": "中短期投資帳戶", "amount": 4263, "reason": "savings 桶 35% 中的 70%，中短期個股" }
    ]
  },
  "notes": "string | null"
}
```

**`previous_month_review` 欄位說明**：
- 首月記錄，或上月 JSON 不存在/`transfer_list` 為空時，整欄填 `null`
- `executed`：`yes`（完成）/ `partial`（部分完成）/ `no`（未完成）
- `actual_amount`：使用者有提供實際金額才填，否則 `null`
- `reason_if_not`：未完成或部分完成時的原因，已完成則 `null`

**`income.carryover_from_last_month` 欄位說明**：
- 詢問使用者「上個月是否有剩餘款項（帳戶中未分配/未花完的餘額）」，有則填入金額並併入本月 `total`，無則填 `0`
- 首月記錄無上月資料時固定填 `0`
- 來源說明記入 `notes`（例如「上月結餘 $X,XXX 併入本月分配」）

**方法 B 時的欄位填法**：

```json
"allocation": {
  "method": "B",
  "strategy": "50/30/20",
  "fixed_expenses": {
    "total": 28000,
    "breakdown": "房貸 25000 + 保費月攤 3000",
    "source": "user_input | last_month"
  },
  "disposable_income": 37000,
  "daily_living_expenses": {
    "total": 14000,
    "breakdown": "餐飲/交通/日用預估",
    "source": "user_input | last_month"
  },
  "discretionary_balance": 20000,
  "debt_payment": {
    "target": "信用卡循環",
    "total_balance": 30000,
    "total_min_payment": 3000,
    "recommended_amount": 13000,
    "strategy": "snowball",
    "rationale": "先繳足所有卡最低應繳，剩餘優先清償餘額較小的卡，使其儘快清零",
    "details": [
      {
        "bank": "A銀行",
        "unpaid_balance": 10000,
        "annual_rate": 0.12,
        "monthly_rate": 0.01,
        "monthly_interest": 100,
        "min_payment": 1000,
        "planned_payment": 10000,
        "remaining_balance": 0
      },
      {
        "bank": "B銀行",
        "unpaid_balance": 20000,
        "annual_rate": 0.15,
        "monthly_rate": 0.0125,
        "monthly_interest": 250,
        "min_payment": 2000,
        "planned_payment": 3000,
        "remaining_balance": 17000
      }
    ],
    "wants_overflow": null
  },
  "buckets": {
    "needs": { "pct": null, "amount": 28000, "description": "固定支出（已直接扣除）" },
    "daily_living": { "pct": null, "amount": 14000, "description": "日常生活費（已直接扣除）" },
    "wants": { "pct": 0.30, "amount": 3000, "description": "彈性消費（彈性餘額還款後剩餘比例，上限為預期生活費）" },
    "savings": {
      "pct": 0.70,
      "amount": 7000,
      "description": "儲蓄/投資（彈性餘額還款後剩餘比例）",
      "breakdown": {
        "emergency_fund": 1050,
        "short_term_goal": 3500,
        "long_term_investment": 735,
        "mid_short_investment": 1715
      }
    }
  },
  "transfer_list": [
    { "destination": "A銀行信用卡還款", "amount": 10000, "reason": "雪球法：餘額較小，優先全額清償以減少帳戶數，本月可全額清零" },
    { "destination": "B銀行信用卡還款", "amount": 3000, "reason": "最低應繳 $2,000 + 雪球法加碼 $1,000（A銀行已全額清償，剩餘加碼轉入），本月未全額清零，剩餘 $17,000" },
    { "destination": "緊急備用金帳戶", "amount": 1050, "reason": "savings 桶 15%，目標未達，補充中" },
    { "destination": "{短期目標名稱}帳戶", "amount": 3500, "reason": "savings 桶 50%，短期目標未達標" },
    { "destination": "長期投資帳戶", "amount": 735, "reason": "savings 桶 35% 中的 30%，長期 ETF" },
    { "destination": "中短期投資帳戶", "amount": 1715, "reason": "savings 桶 35% 中的 70%，中短期個股" }
  ]
}
```

**`buckets.savings.breakdown` 欄位說明**（適用方法 A 與 B，自 2026-07 起）：
- `emergency_fund`：savings 桶 × 15%。若 `emergency_fund` 目標未達標 → 轉入「緊急備用金帳戶」；已達標 → 併入 `long_term_investment`/`mid_short_investment`（仍依 30/70 比例）
- `short_term_goal`：savings 桶 × 50%。依序分配給 `category == "short_term"` 且 `goal_id != "emergency_fund"` 且未達標的目標（依 `target_date` 由近到遠），各列一筆「{目標名稱}帳戶」；若無候選目標 → 併入 `long_term_investment`/`mid_short_investment`
- `long_term_investment`：（savings 桶 × 35% + 上述併入金額）× 30%，轉入「長期投資帳戶」（如 0050 等大盤 ETF）
- `mid_short_investment`：（savings 桶 × 35% + 上述併入金額）× 70%，轉入「中短期投資帳戶」（個股）
- 中長期目標（如 `retirement_default`）的達成進度由「長期投資帳戶」累積金額追蹤（Agent 2/4 負責），Agent 1 不重新計算或提撥

**方法 B 新增欄位說明**：
- `disposable_income`：總收入 − `fixed_expenses.total`（扣除固定支出後的可支配餘額）
- `daily_living_expenses`：日常生活費（餐飲/交通/日用）預算，與 `fixed_expenses` 分開記錄，因其金額會逐月浮動、屬預估而非固定金額
- `discretionary_balance`：`disposable_income` − `debt_payment.total_min_payment` − `daily_living_expenses.total`（彈性餘額），為雪球法加碼還款與 `wants`/`savings` 分配的計算基礎。信用卡最低應繳視為硬性下限，優先於日常生活費扣除
- `buckets.daily_living`：日常生活費桶，`pct` 固定為 `null`（已直接扣除，不參與比例分配）

**`debt_payment` 欄位說明**：
- `total_balance`：所有卡片未繳餘額加總
- `total_min_payment`：所有卡片本期最低應繳加總，自 `disposable_income` 中優先扣除以計算 `discretionary_balance`
- `recommended_amount`：本月建議投入還款總額 = `total_min_payment` + 雪球加碼總額（雪球加碼總額由 `discretionary_balance × 0.5` 與 `Σ未繳餘額 − total_min_payment` 取小值決定）= Σ `details[].planned_payment`
- `strategy`：固定為 `"snowball"`（雪球法：最低應繳已優先扣除，彈性餘額的 50% 優先用於加碼清償餘額較小的卡）
- `details[].min_payment`：該卡本期帳單最低應繳金額（使用者提供）
- `details[].planned_payment`：本月建議該卡實際繳款金額（= `min_payment` + 該卡分配到的雪球加碼金額，≥ `min_payment`）
- `details[].remaining_balance`：本月還款後預估剩餘未繳餘額 = `unpaid_balance − planned_payment`（= 0 表示本月可全額清零）
- 若 `disposable_income − total_min_payment < 0`，於 `rationale` 註明缺口金額與處理方式（見 [1_月度收入分配.md](../../1_分配/1_月度收入分配.md) Step B-3）
- `wants_overflow`：`{ "amount": number, "reason": string } | null`，當 `wants` 桶初算金額超過 `daily_living_expenses` 時，記錄轉入還款（或信用卡已全數繳清時轉入儲蓄投資）的超額部分（見 Step B-4 彈性消費上限檢查）；無超額則為 `null`

**方法 A 時的欄位填法（自 2026-07 起）**：

```json
"allocation": {
  "method": "A",
  "strategy": "50/30/20",
  "fixed_expenses": {
    "total": 28000,
    "breakdown": "房貸 25000 + 保費月攤 3000",
    "source": "user_input | last_month"
  },
  "disposable_income": 54000,
  "daily_living_expenses": {
    "total": 14000,
    "breakdown": "餐飲/交通/日用預估",
    "source": "user_input | last_month"
  },
  "discretionary_balance": 40000,
  "wants_overflow": null,
  "buckets": {
    "needs": { "pct": null, "amount": 28000, "description": "固定支出（已直接扣除）" },
    "daily_living": { "pct": null, "amount": 14000, "description": "日常生活費（已直接扣除）" },
    "wants": { "pct": 0.30, "amount": 12000, "description": "彈性消費（彈性餘額依 wants/savings 比例分配，上限為預期生活費）" },
    "savings": {
      "pct": 0.70,
      "amount": 28000,
      "description": "儲蓄/投資（彈性餘額依 wants/savings 比例分配）",
      "breakdown": {
        "emergency_fund": 4200,
        "short_term_goal": 14000,
        "long_term_investment": 2940,
        "mid_short_investment": 6860
      }
    }
  },
  "transfer_list": [
    { "destination": "緊急備用金帳戶", "amount": 4200, "reason": "savings 桶 15%，目標未達，補充中" },
    { "destination": "{短期目標名稱}帳戶", "amount": 14000, "reason": "savings 桶 50%，短期目標未達標" },
    { "destination": "長期投資帳戶", "amount": 2940, "reason": "savings 桶 35% 中的 30%，長期 ETF" },
    { "destination": "中短期投資帳戶", "amount": 6860, "reason": "savings 桶 35% 中的 70%，中短期個股" }
  ]
}
```

**方法 A 新增欄位說明**：
- `fixed_expenses`、`daily_living_expenses`：與方法 B 同義（Step A-1 詢問，含上月數字預填供確認）
- `disposable_income`：總收入 − `fixed_expenses.total`
- `discretionary_balance`：`disposable_income` − `daily_living_expenses.total`（彈性餘額），為 `wants`/`savings` 分配的計算基礎
- `buckets.wants`/`buckets.savings` 的 `pct`：依 `fin-wise calc allocation` 的 `--wants-ratio`/`--savings-ratio` 正規化後的比例（`wants/(wants+savings)`、`savings/(wants+savings)`）；預設值為 `wants: 0.3, savings: 0.7`，正規化後即為 30:70
- `wants_overflow`：`{ "amount": number, "reason": string } | null`，當 `wants` 桶初算金額超過 `daily_living_expenses` 時，超額全數轉入儲蓄投資（方法 A 無信用卡可轉），`reason` 固定為 `"彈性消費超出預期生活費，轉入儲蓄投資"`；無超額則為 `null`
- 此結構自 2026-07 起套用；2026-06 仍維持「總收入 × 比例」簡易結構（即本文件最上方的基本範例），不回溯調整
- ⚠️ **`config.json` 目前未設定 `members[].allocation`/`allocation_strategy` 欄位**：自 2026-07 起 `needs` 已不再作為總收入的比例使用（改為 Step A-1/B-1 詢問的實際固定支出金額），僅 `wants`/`savings` 比例（來自 `--wants-ratio`/`--savings-ratio`，預設 0.3/0.7）經正規化後用於 Step A-4/B-4 的彈性餘額分配；`allocation_strategy: "50/30/20"` 字串為歷史命名，不代表目前實際比例

## Agent 2 輸出：`data/members/{MEMBER_ID}/portfolio/{YYYYMM}_snapshot.json`

```json
{
  "snapshot_date": "2025-01-31",
  "holdings": [
    {
      "ticker": "string",
      "name": "string",
      "type": "tw_stock | global_etf | tw_etf | fund | bond | crypto | other",
      "currency": "TWD | USD",
      "shares": 100,
      "avg_cost": 50.0,
      "current_price": 55.0,
      "current_value_twd": 5500,
      "unrealized_pnl_twd": 500,
      "unrealized_pnl_pct": 0.10
    }
  ],
  "summary": {
    "total_value_twd": 0,
    "total_cost_twd": 0,
    "total_unrealized_pnl_twd": 0,
    "total_return_pct": 0,
    "allocation": {
      "tw_stock": 0.30,
      "global_etf": 0.30,
      "bonds": 0.20,
      "cash": 0.10,
      "other": 0.10
    },
    "rebalance_needed": false,
    "rebalance_actions": []
  },
  "notes": "string | null"
}
```

## Agent 2 輸出：`data/members/{MEMBER_ID}/insurance/policies.json`（可異動，非唯讀）

```json
{
  "last_updated": "2025-01-31",
  "policies": [
    {
      "id": "string",
      "type": "life | health | accident | disability | annuity | other",
      "insurer": "string",
      "policy_name": "string",
      "sum_insured": 5000000,
      "annual_premium": 30000,
      "expiry": "YYYY-MM-DD | null",
      "notes": "string | null"
    }
  ],
  "gap_analysis": {
    "life_insurance": {
      "recommended": 8000000,
      "current_total": 5000000,
      "gap": 3000000,
      "status": "insufficient | adequate | over_insured"
    },
    "health_insurance": { "status": "adequate", "notes": "健保 + 實支實付" },
    "disability_insurance": { "status": "none", "notes": "建議評估失能照護險" }
  }
}
```

## Agent 3 輸出：`reports/members/{MEMBER_ID}/monthly/{YYYYMM}_income_statement.md`

Markdown 格式，必含章節見 [05-output-and-reporting.md](05-output-and-reporting.md)。

## Agent 3 輸出：`reports/members/{MEMBER_ID}/monthly/{YYYYMM}_balance_sheet.json`

```json
{
  "date": "2025-01-31",
  "assets": {
    "liquid": { "checking": 0, "savings": 0, "emergency_fund": 0 },
    "investment": { "portfolio_value": 0, "other": 0 },
    "real_estate": { "primary_home_value": 0, "rental_value": 0 },
    "retirement": { "labor_pension": 0, "voluntary": 0 },
    "other": 0,
    "total": 0
  },
  "liabilities": {
    "mortgage": { "balance": 0, "monthly_payment": 0 },
    "auto_loan": { "balance": 0 },
    "credit_card": { "balance": 0 },
    "other": 0,
    "total": 0
  },
  "net_worth": 0,
  "vs_last_month": { "change": 0, "pct_change": 0 }
}
```

## Agent 4 輸出：`data/goals/{goal_id}.json`

```json
{
  "goal_id": "retirement",
  "goal_name": "退休規劃",
  "category": "long_term",
  "target_amount": 12000000,
  "target_date": "2050-01-01",
  "current_progress": 2500000,
  "progress_pct": 0.208,
  "monthly_contribution_needed": 15000,
  "status": "on_track | behind | ahead",
  "last_reviewed": "2025-01-01",
  "notes": "string | null"
}
```
