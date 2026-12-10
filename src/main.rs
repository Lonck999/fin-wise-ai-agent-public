use clap::{Parser, Subcommand};
use anyhow::Result;

mod allocation;
mod calc;
mod data;
mod quote;
mod reference;
mod setup;

#[derive(Parser)]
#[command(name = "fin-wise", about = "個人財務管理 CLI 工具", version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 初始化：產生 config.json，建立 data/ 與 reports/ 目錄
    Setup,

    /// 財務試算（複利、退休、保險需求）
    Calc {
        #[command(subcommand)]
        calc: calc::CalcCommands,
    },

    /// 查詢本地資料（月度記錄、組合快照、淨值歷史）
    Data {
        #[command(subcommand)]
        data: data::DataCommands,
    },

    /// 查詢參考數據（稅率、費率、基準值）
    Ref {
        #[command(subcommand)]
        reference: reference::RefCommands,
    },

    /// 查詢即時報價（Yahoo Finance），可選擇直接更新投資組合快照
    Quote(quote::QuoteArgs),
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Setup => setup::run()?,
        Commands::Calc { calc } => calc::run(calc)?,
        Commands::Data { data } => data::run(data)?,
        Commands::Ref { reference } => reference::run(reference)?,
        Commands::Quote(args) => quote::run(args)?,
    }

    Ok(())
}
