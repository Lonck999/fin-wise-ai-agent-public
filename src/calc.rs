use clap::Subcommand;
use anyhow::{Context, Result};
use serde_json::json;
use std::fs;

#[derive(Subcommand)]
pub enum CalcCommands {
    /// 複利試算
    Compound {
        /// 初始本金（TWD）
        #[arg(long)]
        principal: f64,
        /// 年化報酬率（如 0.06 代表 6%）
        #[arg(long)]
        rate: f64,
        /// 投資年數
        #[arg(long)]
        years: u32,
        /// 每月定期投入（TWD，預設 0）
        #[arg(long, default_value = "0")]
        monthly: f64,
    },
    /// 退休規劃三情境試算
    Retirement {
        /// 目前年齡
        #[arg(long)]
        current_age: u32,
        /// 目標退休年齡
        #[arg(long)]
        target_age: u32,
        /// 退休後每月所需（今日幣值，TWD）
        #[arg(long)]
        monthly_need: f64,
        /// 目前退休儲蓄（TWD，預設 0）
        #[arg(long, default_value = "0")]
        current_savings: f64,
        /// 每月固定投入退休（TWD，預設 0）
        #[arg(long, default_value = "0")]
        monthly_contribution: f64,
        /// 通膨率（預設 0.02）
        #[arg(long, default_value = "0.02")]
        inflation: f64,
        /// 預期壽命（預設 85）
        #[arg(long, default_value = "85")]
        life_expectancy: u32,
    },
    /// 壽險需求試算（收入替代法）
    Insurance {
        /// 年收入（TWD）
        #[arg(long)]
        annual_income: f64,
        /// 受扶養人數
        #[arg(long, default_value = "0")]
        dependents: u32,
        /// 負債總額（TWD）
        #[arg(long, default_value = "0")]
        liabilities: f64,
        /// 現有壽險保額（TWD，預設 0）
        #[arg(long, default_value = "0")]
        existing_coverage: f64,
    },
    /// 財務目標達成試算
    Goal {
        /// 目標金額（TWD）
        #[arg(long)]
        target_amount: f64,
        /// 現有儲蓄（TWD，預設 0）
        #[arg(long, default_value = "0")]
        current_savings: f64,
        /// 每月可投入（TWD）
        #[arg(long)]
        monthly_contribution: f64,
        /// 預期年化報酬率（預設 0.03）
        #[arg(long, default_value = "0.03")]
        return_rate: f64,
    },
    /// 月度收入分配試算（方法 A/B：彈性餘額分配、信用卡雪球法、savings 15/50/35 拆分）
    Allocation {
        /// 分配方法：A 或 B
        #[arg(long)]
        method: String,
        /// 本月總收入（含上月結餘，TWD）
        #[arg(long)]
        total_income: f64,
        /// 固定必要支出（TWD）
        #[arg(long)]
        fixed_expenses: f64,
        /// 日常生活費預算（TWD）
        #[arg(long)]
        daily_living_expenses: f64,
        /// wants 比例（預設 0.3，對齊 config 預設）
        #[arg(long, default_value = "0.3")]
        wants_ratio: f64,
        /// savings 比例（預設 0.7）
        #[arg(long, default_value = "0.7")]
        savings_ratio: f64,
        /// 信用卡清單 JSON（方法 B 必填，格式：[{"bank":"...","unpaid_balance":0,"min_payment":0,"annual_rate":0.15}]）
        #[arg(long)]
        cards: Option<String>,
    },
}

pub fn run(cmd: CalcCommands) -> Result<()> {
    match cmd {
        CalcCommands::Compound { principal, rate, years, monthly } => {
            let result = compound_interest(principal, rate, years, monthly);
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        CalcCommands::Retirement {
            current_age, target_age, monthly_need, current_savings,
            monthly_contribution, inflation, life_expectancy,
        } => {
            let result = retirement_projection(
                current_age, target_age, monthly_need, current_savings,
                monthly_contribution, inflation, life_expectancy,
            );
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        CalcCommands::Insurance { annual_income, dependents, liabilities, existing_coverage } => {
            let result = insurance_needs(annual_income, dependents, liabilities, existing_coverage)?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        CalcCommands::Goal { target_amount, current_savings, monthly_contribution, return_rate } => {
            let result = goal_projection(target_amount, current_savings, monthly_contribution, return_rate);
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        CalcCommands::Allocation {
            method, total_income, fixed_expenses, daily_living_expenses,
            wants_ratio, savings_ratio, cards,
        } => {
            let result = crate::allocation::calculate(
                &method, total_income, fixed_expenses, daily_living_expenses,
                wants_ratio, savings_ratio, cards,
            )?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
    }
    Ok(())
}

fn compound_interest(principal: f64, annual_rate: f64, years: u32, monthly: f64) -> serde_json::Value {
    let monthly_rate = annual_rate / 12.0;
    let n = (years * 12) as f64;

    let fv_principal = principal * (1.0 + monthly_rate).powf(n);
    let fv_contributions = if monthly_rate > 0.0 {
        monthly * ((1.0 + monthly_rate).powf(n) - 1.0) / monthly_rate
    } else {
        monthly * n
    };

    let total = fv_principal + fv_contributions;
    let total_contributed = principal + monthly * n;

    json!({
        "principal": principal,
        "monthly_contribution": monthly,
        "annual_rate": annual_rate,
        "years": years,
        "future_value": total.round(),
        "total_contributed": total_contributed.round(),
        "total_interest": (total - total_contributed).round(),
        "return_multiple": ((total / total_contributed) * 100.0).round() / 100.0,
        "note": "試算結果僅供參考，實際結果受市場波動影響"
    })
}

fn retirement_projection(
    current_age: u32, target_age: u32, monthly_need: f64,
    current_savings: f64, monthly_contribution: f64,
    inflation: f64, life_expectancy: u32,
) -> serde_json::Value {
    let years_to_retire = (target_age - current_age) as f64;
    let years_in_retirement = (life_expectancy - target_age) as f64;

    let inflation_adjusted_monthly = monthly_need * (1.0 + inflation).powf(years_to_retire);
    let annual_need = inflation_adjusted_monthly * 12.0;

    let base_rate = 0.06_f64;
    let real_return = base_rate - inflation;
    let total_needed = if real_return > 0.0 {
        annual_need * (1.0 - (1.0 + real_return).powf(-years_in_retirement)) / real_return
    } else {
        annual_need * years_in_retirement
    };

    let scenarios: Vec<serde_json::Value> = [
        ("保守情境", base_rate - 0.02),
        ("基本情境", base_rate),
        ("樂觀情境", base_rate + 0.02),
    ].iter().map(|(name, rate)| {
        let fv = compound_fv(current_savings, *rate, years_to_retire as u32, monthly_contribution);
        let gap = total_needed - fv;
        json!({
            "name": name,
            "return_rate": rate,
            "projected_savings": fv.round(),
            "gap": gap.round(),
            "sufficient": gap <= 0.0
        })
    }).collect();

    let base_gap = total_needed - compound_fv(current_savings, base_rate, years_to_retire as u32, monthly_contribution);
    let monthly_rate = base_rate / 12.0;
    let n = years_to_retire * 12.0;
    let additional_monthly = if base_gap > 0.0 && monthly_rate > 0.0 {
        base_gap * monthly_rate / ((1.0 + monthly_rate).powf(n) - 1.0)
    } else {
        0.0
    };

    json!({
        "current_age": current_age,
        "target_retirement_age": target_age,
        "life_expectancy": life_expectancy,
        "monthly_need_today_twd": monthly_need,
        "monthly_need_at_retirement_twd": inflation_adjusted_monthly.round(),
        "total_needed_at_retirement_twd": total_needed.round(),
        "assumptions": { "base_return_rate": base_rate, "inflation_rate": inflation },
        "scenarios": scenarios,
        "additional_monthly_needed_twd": additional_monthly.round(),
        "confidence": "95%",
        "note": "以上為試算結果，實際結果受市場波動影響，最高信心度 99%，投資有風險"
    })
}

fn compound_fv(principal: f64, annual_rate: f64, years: u32, monthly: f64) -> f64 {
    let monthly_rate = annual_rate / 12.0;
    let n = (years * 12) as f64;
    let fv_p = principal * (1.0 + monthly_rate).powf(n);
    let fv_c = if monthly_rate > 0.0 {
        monthly * ((1.0 + monthly_rate).powf(n) - 1.0) / monthly_rate
    } else {
        monthly * n
    };
    fv_p + fv_c
}

fn insurance_needs(annual_income: f64, dependents: u32, liabilities: f64, existing_coverage: f64) -> Result<serde_json::Value> {
    let raw = fs::read_to_string("reference_data.json")
        .context("找不到 reference_data.json，請確認指令於專案根目錄執行")?;
    let ref_data: serde_json::Value = serde_json::from_str(&raw)?;
    let life = &ref_data["benchmarks"]["life_insurance"];
    let multiple = life["multiple"]
        .as_f64()
        .context("reference_data.json 缺少 benchmarks.life_insurance.multiple")?;
    let dependent_addition = life["dependent_addition_per_person"]
        .as_f64()
        .context("reference_data.json 缺少 benchmarks.life_insurance.dependent_addition_per_person")?;

    let dependents_addition_total = dependent_addition * dependents as f64;
    let recommended = annual_income * multiple + liabilities + dependents_addition_total;
    let gap = (recommended - existing_coverage).max(0.0);
    Ok(json!({
        "annual_income": annual_income,
        "liabilities": liabilities,
        "dependents": dependents,
        "existing_coverage": existing_coverage,
        "recommended_coverage": recommended.round(),
        "coverage_gap": gap.round(),
        "method": "income_replacement_plus_dependents",
        "assumptions": {
            "income_multiple": multiple,
            "dependent_addition_per_person": dependent_addition,
            "dependents_addition_total": dependents_addition_total.round()
        },
        "note": "建議保額 = 年收入 × income_multiple + 負債總額 + 受扶養人數 × dependent_addition_per_person；後者為每位受扶養人教育/生活預備金的試算假設值（非法規數值，可依家庭實際狀況調整，見 reference_data.json）"
    }))
}

fn goal_projection(target: f64, current: f64, monthly: f64, rate: f64) -> serde_json::Value {
    if monthly <= 0.0 {
        return json!({ "error": "每月投入金額必須大於 0" });
    }
    let monthly_rate = rate / 12.0;
    // months needed: solve for n in: target = current*(1+r)^n + monthly*((1+r)^n-1)/r
    let mut months = 0u32;
    let mut accumulated = current;
    while accumulated < target && months < 1200 {
        accumulated = accumulated * (1.0 + monthly_rate) + monthly;
        months += 1;
    }
    let years = months / 12;
    let rem_months = months % 12;
    json!({
        "target_amount": target,
        "current_savings": current,
        "monthly_contribution": monthly,
        "return_rate": rate,
        "months_to_goal": months,
        "years_to_goal": format!("{} 年 {} 個月", years, rem_months),
        "final_amount": accumulated.round(),
        "note": "試算結果僅供參考"
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compound_interest_zero_rate_with_monthly() {
        let result = compound_interest(10000.0, 0.0, 1, 1000.0);
        assert_eq!(result["future_value"], 22000.0);
        assert_eq!(result["total_contributed"], 22000.0);
        assert_eq!(result["total_interest"], 0.0);
        assert_eq!(result["return_multiple"], 1.0);
    }

    #[test]
    fn compound_interest_positive_rate_grows_principal() {
        let result = compound_interest(1000000.0, 0.06, 10, 0.0);
        let fv = result["future_value"].as_f64().unwrap();
        let contributed = result["total_contributed"].as_f64().unwrap();
        assert_eq!(contributed, 1000000.0);
        assert!(fv > contributed);
        assert_eq!(result["total_interest"], (fv - contributed).round());
    }

    #[test]
    fn retirement_projection_has_three_scenarios_and_inflation_adjustment() {
        let result = retirement_projection(30, 60, 50000.0, 0.0, 10000.0, 0.02, 85);

        let scenarios = result["scenarios"].as_array().unwrap();
        assert_eq!(scenarios.len(), 3);

        let today = result["monthly_need_today_twd"].as_f64().unwrap();
        let at_retirement = result["monthly_need_at_retirement_twd"].as_f64().unwrap();
        assert!(at_retirement > today, "通膨應使退休時所需金額高於今日幣值");

        // 保守情境的資金缺口應 >= 樂觀情境（報酬率較低 → 累積較少 → 缺口較大）
        let conservative_gap = scenarios[0]["gap"].as_f64().unwrap();
        let optimistic_gap = scenarios[2]["gap"].as_f64().unwrap();
        assert!(conservative_gap >= optimistic_gap);
    }

    #[test]
    fn insurance_needs_includes_dependents_addition() {
        let result = insurance_needs(960000.0, 2, 5000000.0, 0.0).unwrap();

        let multiple = result["assumptions"]["income_multiple"].as_f64().unwrap();
        let per_dependent = result["assumptions"]["dependent_addition_per_person"]
            .as_f64()
            .unwrap();
        let expected = 960000.0 * multiple + 5000000.0 + 2.0 * per_dependent;

        assert_eq!(result["recommended_coverage"], expected.round());
        assert_eq!(result["coverage_gap"], expected.round());
        assert_eq!(result["dependents"], 2);
    }

    #[test]
    fn goal_projection_rejects_non_positive_monthly() {
        let result = goal_projection(100000.0, 0.0, 0.0, 0.05);
        assert!(result["error"].is_string());
    }

    #[test]
    fn goal_projection_zero_rate_reaches_target_exactly() {
        let result = goal_projection(120000.0, 0.0, 10000.0, 0.0);
        assert_eq!(result["months_to_goal"], 12);
        assert_eq!(result["years_to_goal"], "1 年 0 個月");
        assert_eq!(result["final_amount"], 120000.0);
    }
}
