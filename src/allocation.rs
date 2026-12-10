use anyhow::{bail, Context, Result};
use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

#[derive(Deserialize)]
struct CardInput {
    bank: String,
    unpaid_balance: f64,
    min_payment: f64,
    #[serde(default)]
    annual_rate: Option<f64>,
}

/// 讀取 `reference_data.json` 的 `credit_card.default_annual_rate`（信用卡循環信用預設年利率）。
/// 找不到檔案或欄位時退回法定上限 15%（銀行法第47-1條）。
fn default_card_annual_rate() -> f64 {
    fs::read_to_string("reference_data.json")
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .and_then(|data| data["credit_card"]["default_annual_rate"].as_f64())
        .unwrap_or(0.15)
}

#[derive(Deserialize)]
struct Goal {
    goal_id: String,
    goal_name: String,
    category: String,
    target_amount: f64,
    target_date: String,
    current_progress: f64,
    monthly_contribution_needed: f64,
}

struct CardCalc {
    bank: String,
    unpaid_balance: i64,
    min_payment: i64,
    annual_rate: f64,
    monthly_rate: f64,
    monthly_interest: i64,
    planned_payment: i64,
}

fn r(x: f64) -> i64 {
    x.round() as i64
}

fn round4(x: f64) -> f64 {
    (x * 10000.0).round() / 10000.0
}

fn fmt_amount(n: i64) -> String {
    let s = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    let rev: String = out.chars().rev().collect();
    if n < 0 {
        format!("-{}", rev)
    } else {
        rev
    }
}

fn error(msg: impl Into<String>, deficit: i64) -> Result<Value> {
    Ok(json!({ "error": msg.into(), "deficit": deficit }))
}

#[allow(clippy::too_many_arguments)]
pub fn calculate(
    method: &str,
    total_income: f64,
    fixed_expenses: f64,
    daily_living_expenses: f64,
    wants_ratio: f64,
    savings_ratio: f64,
    cards: Option<String>,
) -> Result<Value> {
    let goals = read_goals().unwrap_or_default();
    calculate_with_goals(
        method,
        total_income,
        fixed_expenses,
        daily_living_expenses,
        wants_ratio,
        savings_ratio,
        cards,
        &goals,
    )
}

#[allow(clippy::too_many_arguments)]
fn calculate_with_goals(
    method: &str,
    total_income: f64,
    fixed_expenses: f64,
    daily_living_expenses: f64,
    wants_ratio: f64,
    savings_ratio: f64,
    cards: Option<String>,
    goals: &[Goal],
) -> Result<Value> {
    let method = method.to_uppercase();
    if method != "A" && method != "B" {
        bail!("--method 必須是 A 或 B");
    }

    let total_income_i = r(total_income);
    let fixed_expenses_i = r(fixed_expenses);
    let daily_living_i = r(daily_living_expenses);

    let disposable_income_i = total_income_i - fixed_expenses_i;
    if disposable_income_i < 0 {
        return error("固定支出已超過總收入，分配計算暫停", -disposable_income_i);
    }

    let norm = wants_ratio + savings_ratio;
    let wants_pct = round4(wants_ratio / norm);
    let savings_pct = round4(savings_ratio / norm);

    if method == "A" {
        let discretionary_i = disposable_income_i - daily_living_i;
        if discretionary_i < 0 {
            return error(
                "固定支出與日常生活費預算合計已超過總收入，分配計算暫停",
                -discretionary_i,
            );
        }

        let wants_initial = r(discretionary_i as f64 * wants_pct);
        let mut savings_s = discretionary_i - wants_initial;

        let (wants, wants_overflow) = if wants_initial > daily_living_i {
            let overflow = wants_initial - daily_living_i;
            savings_s += overflow;
            (
                daily_living_i,
                json!({ "amount": overflow, "reason": "彈性消費超出預期生活費，轉入儲蓄投資" }),
            )
        } else {
            (wants_initial, Value::Null)
        };

        let (breakdown, transfer_list) = savings_breakdown(savings_s, goals);

        return Ok(json!({
            "method": "A",
            "disposable_income": disposable_income_i,
            "daily_living_expenses": daily_living_i,
            "discretionary_balance": discretionary_i,
            "debt_payment": Value::Null,
            "buckets": {
                "wants": { "pct": wants_pct, "amount": wants },
                "savings": { "pct": savings_pct, "amount": savings_s, "breakdown": breakdown }
            },
            "wants_overflow": wants_overflow,
            "transfer_list": transfer_list
        }));
    }

    // 方法 B
    let cards_str = cards.context("方法 B 需要 --cards 參數（信用卡清單 JSON）")?;
    let cards_input: Vec<CardInput> =
        serde_json::from_str(&cards_str).context("--cards JSON 格式錯誤")?;
    if cards_input.is_empty() {
        bail!("方法 B 的 --cards 不可為空陣列");
    }

    let default_annual_rate = default_card_annual_rate();
    let mut cards_calc: Vec<CardCalc> = cards_input
        .iter()
        .map(|c| {
            let unpaid_balance = r(c.unpaid_balance);
            let min_payment = r(c.min_payment);
            let annual_rate = c.annual_rate.unwrap_or(default_annual_rate);
            let monthly_rate = annual_rate / 12.0;
            CardCalc {
                bank: c.bank.clone(),
                unpaid_balance,
                min_payment,
                annual_rate,
                monthly_rate: round4(monthly_rate),
                monthly_interest: r(unpaid_balance as f64 * monthly_rate),
                planned_payment: min_payment,
            }
        })
        .collect();

    let total_min_payment_i: i64 = cards_calc.iter().map(|c| c.min_payment).sum();
    let disposable_after_min_i = disposable_income_i - total_min_payment_i;
    if disposable_after_min_i < 0 {
        return error(
            "固定支出加信用卡最低應繳合計已超過總收入，分配計算暫停",
            -disposable_after_min_i,
        );
    }

    let discretionary_i = disposable_after_min_i - daily_living_i;
    if discretionary_i < 0 {
        return error(
            "固定支出、信用卡最低應繳與日常生活費預算合計已超過總收入，分配計算暫停",
            -discretionary_i,
        );
    }

    // 雪球法：彈性餘額的 50% 優先投入「未繳餘額（扣 min_payment 後）」最小的卡
    let total_remaining: i64 = cards_calc
        .iter()
        .map(|c| (c.unpaid_balance - c.min_payment).max(0))
        .sum();
    let mut snowball_pool = r(discretionary_i as f64 * 0.5).min(total_remaining.max(0));

    let mut order: Vec<usize> = (0..cards_calc.len()).collect();
    order.sort_by_key(|&i| cards_calc[i].unpaid_balance - cards_calc[i].min_payment);
    for &i in &order {
        if snowball_pool <= 0 {
            break;
        }
        let rem = (cards_calc[i].unpaid_balance - cards_calc[i].min_payment).max(0);
        let take = snowball_pool.min(rem);
        if take > 0 {
            cards_calc[i].planned_payment += take;
            snowball_pool -= take;
        }
    }

    let snowball_used: i64 = cards_calc
        .iter()
        .map(|c| c.planned_payment - c.min_payment)
        .sum();
    let after_debt_i = discretionary_i - snowball_used;

    let wants_initial = r(after_debt_i as f64 * wants_pct);
    let mut savings_s = after_debt_i - wants_initial;

    let mut debt_wants_overflow = Value::Null;
    let wants = if wants_initial > daily_living_i {
        let original_overflow = wants_initial - daily_living_i;
        let mut overflow = original_overflow;

        let mut order2: Vec<usize> = (0..cards_calc.len()).collect();
        order2.sort_by_key(|&i| cards_calc[i].unpaid_balance - cards_calc[i].planned_payment);
        for &i in &order2 {
            if overflow <= 0 {
                break;
            }
            let rem = cards_calc[i].unpaid_balance - cards_calc[i].planned_payment;
            if rem <= 0 {
                continue;
            }
            let take = overflow.min(rem);
            cards_calc[i].planned_payment += take;
            overflow -= take;
        }

        let reason = if overflow > 0 {
            savings_s += overflow;
            "彈性消費超出預期生活費，信用卡已全數繳清，轉入儲蓄投資"
        } else {
            "彈性消費超出預期生活費，轉入信用卡還款"
        };
        debt_wants_overflow = json!({ "amount": original_overflow, "reason": reason });
        daily_living_i
    } else {
        wants_initial
    };

    let total_balance_i: i64 = cards_calc.iter().map(|c| c.unpaid_balance).sum();
    let recommended_amount: i64 = cards_calc.iter().map(|c| c.planned_payment).sum();

    let details: Vec<Value> = cards_calc
        .iter()
        .map(|c| {
            let remaining_balance = c.unpaid_balance - c.planned_payment;
            json!({
                "bank": c.bank,
                "unpaid_balance": c.unpaid_balance,
                "annual_rate": c.annual_rate,
                "monthly_rate": c.monthly_rate,
                "monthly_interest": c.monthly_interest,
                "min_payment": c.min_payment,
                "planned_payment": c.planned_payment,
                "remaining_balance": remaining_balance
            })
        })
        .collect();

    let debt_payment = json!({
        "target": "信用卡循環",
        "total_balance": total_balance_i,
        "total_min_payment": total_min_payment_i,
        "recommended_amount": recommended_amount,
        "strategy": "snowball",
        "rationale": "先繳足所有卡最低應繳，剩餘優先清償餘額較小的卡，使其儘快清零",
        "details": details,
        "wants_overflow": debt_wants_overflow
    });

    let mut transfer_list: Vec<Value> = cards_calc
        .iter()
        .filter(|c| c.planned_payment > 0)
        .map(|c| {
            let snowball_add = c.planned_payment - c.min_payment;
            let remaining_balance = c.unpaid_balance - c.planned_payment;
            let status = if remaining_balance == 0 {
                "本月可全額清零".to_string()
            } else {
                format!("本月未全額清零，剩餘 ${}", fmt_amount(remaining_balance))
            };
            let reason = if snowball_add > 0 {
                format!(
                    "最低應繳 ${} + 雪球法加碼 ${}，餘額較小優先清償，{}",
                    fmt_amount(c.min_payment),
                    fmt_amount(snowball_add),
                    status
                )
            } else {
                format!("最低應繳 ${}，{}", fmt_amount(c.min_payment), status)
            };
            json!({
                "destination": format!("{}信用卡還款", c.bank),
                "amount": c.planned_payment,
                "reason": reason
            })
        })
        .collect();

    let (breakdown, mut savings_transfers) = savings_breakdown(savings_s, goals);
    transfer_list.append(&mut savings_transfers);

    Ok(json!({
        "method": "B",
        "disposable_income": disposable_income_i,
        "daily_living_expenses": daily_living_i,
        "discretionary_balance": discretionary_i,
        "debt_payment": debt_payment,
        "buckets": {
            "wants": { "pct": wants_pct, "amount": wants },
            "savings": { "pct": savings_pct, "amount": savings_s, "breakdown": breakdown }
        },
        "wants_overflow": Value::Null,
        "transfer_list": transfer_list
    }))
}

/// savings 桶（金額 S）依 15/50/35 拆分為 emergency_fund / short_term_goal /
/// long_term_investment / mid_short_investment，並產生對應的 transfer_list 項目。
/// 全程使用殘差法計算，保證四項加總恰等於 S。
fn savings_breakdown(s: i64, goals: &[Goal]) -> (Value, Vec<Value>) {
    let mut transfer_list = Vec::new();

    let emergency_pool = r(s as f64 * 0.15);
    let emergency_not_met = goals
        .iter()
        .find(|g| g.goal_id == "emergency_fund")
        .is_some_and(|g| g.current_progress < g.target_amount);

    let emergency_fund_amt = if emergency_not_met {
        transfer_list.push(json!({
            "destination": "緊急備用金帳戶",
            "amount": emergency_pool,
            "reason": "savings 桶 15%，目標未達，補充中"
        }));
        emergency_pool
    } else {
        0
    };

    let short_term_pool = r(s as f64 * 0.50);
    let mut remaining = short_term_pool;

    let far_future = NaiveDate::from_ymd_opt(9999, 12, 31).unwrap();
    let mut candidates: Vec<&Goal> = goals
        .iter()
        .filter(|g| {
            g.category == "short_term"
                && g.goal_id != "emergency_fund"
                && g.current_progress < g.target_amount
        })
        .collect();
    candidates.sort_by_key(|g| {
        NaiveDate::parse_from_str(&g.target_date, "%Y-%m-%d").unwrap_or(far_future)
    });

    for g in &candidates {
        if remaining == 0 {
            break;
        }
        let need = r(g.monthly_contribution_needed);
        let alloc = remaining.min(need.max(0));
        if alloc > 0 {
            transfer_list.push(json!({
                "destination": format!("{}帳戶", g.goal_name),
                "amount": alloc,
                "reason": "savings 桶 50%，短期目標未達標"
            }));
            remaining -= alloc;
        }
    }
    let short_term_goal_amt = short_term_pool - remaining;

    let investment_total = s - emergency_fund_amt - short_term_goal_amt;
    let long_term = r(investment_total as f64 * 0.30);
    let mid_short = investment_total - long_term;

    transfer_list.push(json!({
        "destination": "長期投資帳戶",
        "amount": long_term,
        "reason": "savings 桶 35% 中的 30%，長期 ETF"
    }));
    transfer_list.push(json!({
        "destination": "中短期投資帳戶",
        "amount": mid_short,
        "reason": "savings 桶 35% 中的 70%，中短期個股"
    }));

    let breakdown = json!({
        "emergency_fund": emergency_fund_amt,
        "short_term_goal": short_term_goal_amt,
        "long_term_investment": long_term,
        "mid_short_investment": mid_short
    });

    (breakdown, transfer_list)
}

fn read_goals() -> Result<Vec<Goal>> {
    let config_raw = fs::read_to_string("config.json").context("找不到 config.json")?;
    let config: Value = serde_json::from_str(&config_raw)?;
    let base_dir = config["base_dir"].as_str().unwrap_or(".");
    let member = config["active_member"].as_str().unwrap_or("me");
    let dir = format!("{}/data/members/{}/goals", base_dir, member);

    let mut goals = Vec::new();
    if Path::new(&dir).exists() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            if entry.file_name().to_string_lossy().ends_with(".json") {
                let raw = fs::read_to_string(entry.path())?;
                if let Ok(g) = serde_json::from_str::<Goal>(&raw) {
                    goals.push(g);
                }
            }
        }
    }
    Ok(goals)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_goals() -> Vec<Goal> {
        vec![
            Goal {
                goal_id: "emergency_fund".into(),
                goal_name: "緊急備用金達標".into(),
                category: "short_term".into(),
                target_amount: 90000.0,
                target_date: "2027-06-30".into(),
                current_progress: 0.0,
                monthly_contribution_needed: 7500.0,
            },
            Goal {
                goal_id: "japan_trip_2026".into(),
                goal_name: "日本旅遊基金".into(),
                category: "short_term".into(),
                target_amount: 50000.0,
                target_date: "2026-12-31".into(),
                current_progress: 0.0,
                monthly_contribution_needed: 8333.0,
            },
            Goal {
                goal_id: "retirement_default".into(),
                goal_name: "長期累積（退休預備金，預設目標）".into(),
                category: "long_term".into(),
                target_amount: 9937657.0,
                target_date: "2054-01-01".into(),
                current_progress: 0.0,
                monthly_contribution_needed: 11441.0,
            },
        ]
    }

    #[test]
    fn method_b_snowball_and_breakdown() {
        let goals = sample_goals();
        let cards = serde_json::to_string(&json!([
            { "bank": "國泰", "unpaid_balance": 52075, "min_payment": 5200 },
            { "bank": "玉山", "unpaid_balance": 11706, "min_payment": 1200 }
        ]))
        .unwrap();

        let result =
            calculate_with_goals("B", 50000.0, 10000.0, 15000.0, 0.3, 0.7, Some(cards), &goals)
                .unwrap();

        assert_eq!(result["discretionary_balance"], 18600);
        let debt = &result["debt_payment"];
        assert_eq!(debt["recommended_amount"], 15700);

        let details = debt["details"].as_array().unwrap();
        let yushan = details.iter().find(|d| d["bank"] == "玉山").unwrap();
        assert_eq!(yushan["planned_payment"], 10500);
        assert_eq!(yushan["remaining_balance"], 1206);
        let cathay = details.iter().find(|d| d["bank"] == "國泰").unwrap();
        assert_eq!(cathay["planned_payment"], 5200);
        assert_eq!(cathay["remaining_balance"], 46875);

        let buckets = &result["buckets"];
        assert_eq!(buckets["wants"]["amount"], 2790);
        assert_eq!(buckets["savings"]["amount"], 6510);

        let breakdown = &buckets["savings"]["breakdown"];
        let sum = breakdown["emergency_fund"].as_i64().unwrap()
            + breakdown["short_term_goal"].as_i64().unwrap()
            + breakdown["long_term_investment"].as_i64().unwrap()
            + breakdown["mid_short_investment"].as_i64().unwrap();
        assert_eq!(sum, 6510);
    }

    #[test]
    fn method_a_breakdown_with_overflow_merge() {
        let goals = sample_goals();
        // total_income - fixed_expenses = 40000；discretionary = 40000 - 15000 = 25000
        let result =
            calculate_with_goals("A", 50000.0, 10000.0, 15000.0, 0.3, 0.7, None, &goals).unwrap();

        assert_eq!(result["discretionary_balance"], 25000);
        let buckets = &result["buckets"];
        assert_eq!(buckets["wants"]["amount"], 7500);
        assert_eq!(buckets["savings"]["amount"], 17500);

        let breakdown = &buckets["savings"]["breakdown"];
        assert_eq!(breakdown["emergency_fund"], 2625);
        assert_eq!(breakdown["short_term_goal"], 8333);
        assert_eq!(breakdown["long_term_investment"], 1963);
        assert_eq!(breakdown["mid_short_investment"], 4579);

        let sum = breakdown["emergency_fund"].as_i64().unwrap()
            + breakdown["short_term_goal"].as_i64().unwrap()
            + breakdown["long_term_investment"].as_i64().unwrap()
            + breakdown["mid_short_investment"].as_i64().unwrap();
        assert_eq!(sum, 17500);
    }
}
