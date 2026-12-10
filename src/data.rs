use clap::Subcommand;
use anyhow::{Result, Context};
use std::fs;
use std::path::Path;

#[derive(Subcommand)]
pub enum DataCommands {
    /// 查詢月度收入記錄
    Monthly {
        /// 月份（YYYYMM，如 202501）
        #[arg(long)]
        month: Option<String>,
        /// 顯示最近 N 個月
        #[arg(long, default_value = "1")]
        last: u32,
    },
    /// 查詢投資組合快照
    Portfolio {
        /// 月份（YYYYMM）
        #[arg(long)]
        month: Option<String>,
        /// 最新快照
        #[arg(long)]
        latest: bool,
    },
    /// 查詢淨值歷史
    Networth {
        /// 顯示最近 N 個月
        #[arg(long, default_value = "12")]
        last: u32,
        /// 顯示最新一筆
        #[arg(long)]
        latest: bool,
    },
    /// 查詢財務目標
    Goals {
        /// 目標 ID
        #[arg(long)]
        id: Option<String>,
        /// 顯示所有目標
        #[arg(long)]
        all: bool,
    },
    /// 查詢保單清單
    Insurance,
}

pub fn run(cmd: DataCommands) -> Result<()> {
    let config_raw = fs::read_to_string("config.json")
        .context("找不到 config.json，請先執行 fin-wise setup")?;
    let config: serde_json::Value = serde_json::from_str(&config_raw)?;
    let base_dir = config["base_dir"].as_str().unwrap_or(".");
    let member = config["active_member"].as_str().unwrap_or("me");

    match cmd {
        DataCommands::Monthly { month, last: _ } => {
            let dir = format!("{}/data/members/{}/monthly", base_dir, member);
            if let Some(m) = month {
                let path = format!("{}/{}_income.json", dir, m);
                print_json_file(&path)?;
            } else {
                list_dir_files(&dir, "_income.json")?;
            }
        }
        DataCommands::Portfolio { month, latest } => {
            let dir = format!("{}/data/members/{}/portfolio", base_dir, member);
            if latest {
                find_latest_file(&dir, "_snapshot.json")?;
            } else if let Some(m) = month {
                let path = format!("{}/{}_snapshot.json", dir, m);
                print_json_file(&path)?;
            }
        }
        DataCommands::Networth { last, latest } => {
            let dir = format!("{}/reports/members/{}/monthly", base_dir, member);
            if latest {
                find_latest_file(&dir, "_balance_sheet.json")?;
            } else {
                list_dir_files_n(&dir, "_balance_sheet.json", last)?;
            }
        }
        DataCommands::Goals { id, all } => {
            let dir = format!("{}/data/members/{}/goals", base_dir, member);
            if all || id.is_none() {
                list_dir_files(&dir, ".json")?;
            } else if let Some(goal_id) = id {
                let path = format!("{}/{}.json", dir, goal_id);
                print_json_file(&path)?;
            }
        }
        DataCommands::Insurance => {
            let path = format!("{}/data/members/{}/insurance/policies.json", base_dir, member);
            print_json_file(&path)?;
        }
    }
    Ok(())
}

fn print_json_file(path: &str) -> Result<()> {
    if !Path::new(path).exists() {
        println!("⚠️  找不到：{}", path);
        return Ok(());
    }
    let raw = fs::read_to_string(path)?;
    let val: serde_json::Value = serde_json::from_str(&raw)?;
    println!("{}", serde_json::to_string_pretty(&val)?);
    Ok(())
}

fn list_dir_files(dir: &str, suffix: &str) -> Result<()> {
    let path = Path::new(dir);
    if !path.exists() {
        println!("⚠️  目錄不存在：{}", dir);
        return Ok(());
    }
    let mut files: Vec<_> = fs::read_dir(path)?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().ends_with(suffix))
        .collect();
    files.sort_by_key(|e| e.file_name());
    for f in &files {
        println!("{}", f.path().display());
    }
    Ok(())
}

fn list_dir_files_n(dir: &str, suffix: &str, n: u32) -> Result<()> {
    let path = Path::new(dir);
    if !path.exists() { return Ok(()); }
    let mut files: Vec<_> = fs::read_dir(path)?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().ends_with(suffix))
        .collect();
    files.sort_by_key(|e| e.file_name());
    files.reverse();
    for f in files.iter().take(n as usize) {
        println!("{}", f.path().display());
    }
    Ok(())
}

fn find_latest_file(dir: &str, suffix: &str) -> Result<()> {
    let path = Path::new(dir);
    if !path.exists() {
        println!("⚠️  目錄不存在：{}", dir);
        return Ok(());
    }
    let mut files: Vec<_> = fs::read_dir(path)?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().ends_with(suffix))
        .collect();
    files.sort_by_key(|e| e.file_name());
    if let Some(latest) = files.last() {
        print_json_file(&latest.path().to_string_lossy())?;
    } else {
        println!("⚠️  找不到任何 {} 檔案", suffix);
    }
    Ok(())
}
