use anyhow::Result;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use serde_json::json;

fn prompt(question: &str, default: &str) -> String {
    if default.is_empty() {
        print!("{}: ", question);
    } else {
        print!("{} [{}]: ", question, default);
    }
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let trimmed = input.trim().to_string();
    if trimmed.is_empty() {
        default.to_string()
    } else {
        trimmed
    }
}

fn prompt_allocation() -> (f64, f64, f64) {
    println!("\n資金分配策略（必要支出 / 彈性消費 / 儲蓄投資）");
    println!("  1) 50/30/20（預設，均衡型）");
    println!("  2) 60/20/20（壓縮彈性消費，適合高固定支出）");
    println!("  3) 40/30/30（積極儲蓄型）");
    println!("  4) 自訂");
    let choice = prompt("請選擇", "1");
    match choice.as_str() {
        "2" => (0.60, 0.20, 0.20),
        "3" => (0.40, 0.30, 0.30),
        "4" => loop {
            let needs_str = prompt("必要支出 %（整數，如 50）", "50");
            let wants_str = prompt("彈性消費 %（整數，如 30）", "30");
            let savings_str = prompt("儲蓄投資 %（整數，如 20）", "20");
            let needs: f64 = needs_str.parse().unwrap_or(50.0) / 100.0;
            let wants: f64 = wants_str.parse().unwrap_or(30.0) / 100.0;
            let savings: f64 = savings_str.parse().unwrap_or(20.0) / 100.0;
            let total = needs + wants + savings;
            if (total - 1.0).abs() < 0.005 {
                return (needs, wants, savings);
            }
            println!(
                "⚠️  三桶比例合計必須為 100%（目前 {:.0}%），請重新輸入",
                total * 100.0
            );
        },
        _ => (0.50, 0.30, 0.20),
    }
}

pub fn run() -> Result<()> {
    println!("🌟 歡迎使用 fin-wise 財務管理系統！");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("請回答幾個基本問題完成初始化設定。\n");

    let name = prompt("你的名字（顯示用）", "主要用戶");

    let id_raw = prompt("成員 ID（英數字 + 底線，用於資料夾命名）", "me");
    let id: String = id_raw
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    let id = if id.is_empty() {
        "me".to_string()
    } else {
        id.to_lowercase()
    };

    let (needs, wants, savings) = prompt_allocation();

    let needs_pct = (needs * 100.0).round() as u32;
    let wants_pct = (wants * 100.0).round() as u32;
    let savings_pct = (savings * 100.0).round() as u32;
    let strategy_label = format!("{}/{}/{}", needs_pct, wants_pct, savings_pct);

    let base_dir = std::env::current_dir()?.to_string_lossy().to_string();

    let config = json!({
        "base_dir": base_dir,
        "active_member": id,
        "members": [
            {
                "id": id,
                "name": name,
                "role": "primary",
                "allocation_strategy": strategy_label,
                "allocation": {
                    "needs": needs,
                    "wants": wants,
                    "savings": savings
                }
            }
        ]
    });

    fs::write("config.json", serde_json::to_string_pretty(&config)?)?;

    println!("\n✅ config.json 已產生");
    println!("   成員：{} ({})", config["members"][0]["name"], id);
    println!("   分配策略：{}", strategy_label);
    println!();

    let member_dirs = [
        format!("data/members/{}/monthly", id),
        format!("data/members/{}/portfolio", id),
        format!("data/members/{}/insurance", id),
        format!("data/members/{}/goals", id),
        format!("reports/members/{}/monthly", id),
        format!("reports/members/{}/quarterly", id),
    ];
    for dir in &member_dirs {
        fs::create_dir_all(Path::new(dir))?;
        println!("📁 {}", dir);
    }

    let shared_dirs = [
        "data/family/goals",
        "reports/family/quarterly",
        "reports/annual",
    ];
    for dir in &shared_dirs {
        fs::create_dir_all(Path::new(dir))?;
        println!("📁 {}", dir);
    }

    println!();
    if !Path::new("reference_data.json").exists() {
        println!("⚠️  reference_data.json 不存在，請確認檔案已放置於專案根目錄");
    } else {
        println!("✅ reference_data.json 已找到");
    }

    println!("\n🎉 初始化完成！");
    println!("   下一步：載入 0_初始化/0_首次建立.md，讓 Claude 引導你建立初始財務快照。");
    Ok(())
}
