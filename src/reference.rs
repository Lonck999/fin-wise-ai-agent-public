use clap::Subcommand;
use anyhow::{Result, Context};
use std::fs;

#[derive(Subcommand)]
pub enum RefCommands {
    /// 查詢所得稅稅率級距
    Tax {
        /// 稅務年度（如 2024）
        #[arg(long)]
        year: u32,
    },
    /// 查詢勞保費率
    LaborInsurance,
    /// 查詢勞退提撥率
    LaborPension,
    /// 查詢健保費率
    HealthInsurance,
    /// 查詢財務健康基準值
    Benchmarks,
    /// 顯示參考資料庫統計
    Stats,
}

pub fn run(cmd: RefCommands) -> Result<()> {
    let raw = fs::read_to_string("reference_data.json")
        .context("找不到 reference_data.json，請確認檔案存在於專案根目錄")?;
    let data: serde_json::Value = serde_json::from_str(&raw)?;

    match cmd {
        RefCommands::Tax { year } => {
            let key = year.to_string();
            if let Some(tax) = data["tax_rules"].get(&key) {
                println!("{}", serde_json::to_string_pretty(tax)?);
            } else {
                println!("⚠️  找不到 {} 年所得稅資料，請更新 reference_data.json", year);
            }
        }
        RefCommands::LaborInsurance => {
            println!("{}", serde_json::to_string_pretty(&data["labor_insurance"])?);
        }
        RefCommands::LaborPension => {
            println!("{}", serde_json::to_string_pretty(&data["labor_pension"])?);
        }
        RefCommands::HealthInsurance => {
            println!("{}", serde_json::to_string_pretty(&data["national_health_insurance"])?);
        }
        RefCommands::Benchmarks => {
            println!("{}", serde_json::to_string_pretty(&data["benchmarks"])?);
        }
        RefCommands::Stats => {
            println!("📊 reference_data.json 統計");
            println!("版本：{}", data["version"]);
            println!("最後更新：{}", data["last_updated"]);
            if let Some(tax) = data["tax_rules"].as_object() {
                println!("稅務資料年度：{:?}", tax.keys().collect::<Vec<_>>());
            }
        }
    }
    Ok(())
}
