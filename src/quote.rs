use clap::Args;
use anyhow::{Result, Context, bail};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use serde_json::{json, Value};

#[derive(Args)]
pub struct QuoteArgs {
    /// 股票代碼，逗號分隔（如 0050.TW,1802.TW）。未指定時讀取最新投資組合快照的所有持股
    #[arg(long)]
    pub tickers: Option<String>,

    /// 將取得的市價寫回最新投資組合快照（更新市值、損益、資產配置）
    #[arg(long)]
    pub update_portfolio: bool,
}

struct Quote {
    price: f64,
    currency: String,
    time: String,
}

/// 從 Yahoo Finance Chart API 取得最新報價
fn fetch_quote(symbol: &str) -> Result<Quote> {
    let url = format!(
        "https://query1.finance.yahoo.com/v8/finance/chart/{}?interval=1d&range=1d",
        symbol
    );
    let resp: Value = ureq::get(&url)
        .set("User-Agent", "Mozilla/5.0")
        .call()
        .with_context(|| format!("呼叫 Yahoo Finance API 失敗：{}", symbol))?
        .into_json()
        .with_context(|| format!("解析 Yahoo Finance 回應失敗：{}", symbol))?;

    let result = &resp["chart"]["result"][0];
    if result.is_null() {
        bail!("查無資料：{}", symbol);
    }
    let meta = &result["meta"];
    let price = meta["regularMarketPrice"]
        .as_f64()
        .with_context(|| format!("找不到市價：{}", symbol))?;
    let currency = meta["currency"].as_str().unwrap_or("").to_string();
    let timestamp = meta["regularMarketTime"].as_i64().unwrap_or(0);
    let time = chrono::DateTime::from_timestamp(timestamp, 0)
        .map(|t| t.to_rfc3339())
        .unwrap_or_default();

    Ok(Quote { price, currency, time })
}

/// 將不含交易所後綴的代碼轉成 Yahoo Finance 代碼（台股加 .TW）
fn yahoo_symbol(ticker: &str, currency: &str) -> String {
    if ticker.contains('.') {
        ticker.to_string()
    } else if currency == "TWD" {
        format!("{}.TW", ticker)
    } else {
        ticker.to_string()
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn round4(v: f64) -> f64 {
    (v * 10000.0).round() / 10000.0
}

pub fn run(args: QuoteArgs) -> Result<()> {
    let config_raw = fs::read_to_string("config.json")
        .context("找不到 config.json，請先執行 fin-wise setup")?;
    let config: Value = serde_json::from_str(&config_raw)?;
    let base_dir = config["base_dir"].as_str().unwrap_or(".");
    let member = config["active_member"].as_str().unwrap_or("me");

    if args.update_portfolio {
        return update_portfolio(base_dir, member);
    }

    let tickers: Vec<String> = match &args.tickers {
        Some(t) => t.split(',').map(|s| s.trim().to_string()).collect(),
        None => bail!("請用 --tickers 指定股票代碼（逗號分隔），或加上 --update-portfolio 自動讀取投資組合快照"),
    };

    for ticker in tickers {
        match fetch_quote(&ticker) {
            Ok(q) => println!("{}: {} {}（時間 {}）", ticker, q.price, q.currency, q.time),
            Err(e) => println!("{}: 查詢失敗 - {}", ticker, e),
        }
    }
    Ok(())
}

fn update_portfolio(base_dir: &str, member: &str) -> Result<()> {
    let dir = format!("{}/data/members/{}/portfolio", base_dir, member);
    let dir_path = Path::new(&dir);
    if !dir_path.exists() {
        bail!("找不到投資組合目錄：{}", dir);
    }

    let mut files: Vec<_> = fs::read_dir(dir_path)?
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().ends_with("_snapshot.json"))
        .collect();
    files.sort_by_key(|e| e.file_name());
    let latest = files.last().context("找不到任何投資組合快照")?;
    let snapshot_path = latest.path();

    let raw = fs::read_to_string(&snapshot_path)?;
    let mut snapshot: Value = serde_json::from_str(&raw)?;

    let holdings = snapshot["holdings"]
        .as_array_mut()
        .context("快照格式錯誤：缺少 holdings")?;

    let mut total_value = 0.0;
    let mut total_cost = 0.0;
    let mut type_values: HashMap<String, f64> = HashMap::new();
    let mut latest_quote_time = String::new();
    let mut skipped_fx = Vec::new();

    for holding in holdings.iter_mut() {
        let ticker = holding["ticker"].as_str().unwrap_or("").to_string();
        let currency = holding["currency"].as_str().unwrap_or("TWD").to_string();
        let shares = holding["shares"].as_f64().unwrap_or(0.0);
        let avg_cost = holding["avg_cost"].as_f64().unwrap_or(0.0);
        let htype = holding["type"].as_str().unwrap_or("other").to_string();

        if currency != "TWD" {
            // 外幣資產需要匯率換算才能算出 *_twd 欄位，本指令暫不處理，維持原值
            skipped_fx.push(ticker.clone());
            let prev_value = holding["current_value_twd"].as_f64().unwrap_or(0.0);
            total_value += prev_value;
            total_cost += shares * avg_cost; // 僅用於計算配置佔比的近似基準
            *type_values.entry(htype).or_insert(0.0) += prev_value;
            continue;
        }

        let symbol = yahoo_symbol(&ticker, &currency);
        let quote = fetch_quote(&symbol).with_context(|| format!("更新 {} 失敗", ticker))?;

        let current_value = shares * quote.price;
        let cost = shares * avg_cost;
        let pnl = current_value - cost;
        let pnl_pct = if cost != 0.0 { round4(pnl / cost) } else { 0.0 };

        holding["current_price"] = json!(quote.price);
        holding["current_value_twd"] = json!(round2(current_value));
        holding["unrealized_pnl_twd"] = json!(round2(pnl));
        holding["unrealized_pnl_pct"] = json!(pnl_pct);

        total_value += current_value;
        total_cost += cost;
        *type_values.entry(htype).or_insert(0.0) += current_value;
        latest_quote_time = quote.time;
    }

    let total_pnl = total_value - total_cost;
    let total_return_pct = if total_cost != 0.0 { round4(total_pnl / total_cost) } else { 0.0 };

    snapshot["summary"]["total_value_twd"] = json!(round2(total_value));
    snapshot["summary"]["total_cost_twd"] = json!(round2(total_cost));
    snapshot["summary"]["total_unrealized_pnl_twd"] = json!(round2(total_pnl));
    snapshot["summary"]["total_return_pct"] = json!(total_return_pct);

    if let Some(allocation) = snapshot["summary"]["allocation"].as_object_mut() {
        for (key, val) in allocation.iter_mut() {
            let type_value = type_values.get(key).copied().unwrap_or(0.0);
            *val = json!(if total_value != 0.0 {
                round4(type_value / total_value)
            } else {
                0.0
            });
        }
    }

    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let mut note = format!(
        "市價已由 fin-wise quote --update-portfolio 於 {} 更新（資料來源：Yahoo Finance Chart API，最後報價時間 {}）。allocation 已改以市值基準計算。",
        today, latest_quote_time
    );
    if !skipped_fx.is_empty() {
        note.push_str(&format!(
            " 以下持股為外幣資產，本指令未做匯率換算，*_twd 欄位維持原值：{}。",
            skipped_fx.join(", ")
        ));
    }
    snapshot["notes"] = json!(note);

    fs::write(&snapshot_path, serde_json::to_string_pretty(&snapshot)? + "\n")?;

    println!("✅ 已更新 {}", snapshot_path.display());
    println!(
        "總市值：{:.2}　總成本：{:.2}　總損益：{:.2}　總報酬率：{:.2}%",
        total_value,
        total_cost,
        total_pnl,
        total_return_pct * 100.0
    );
    if !skipped_fx.is_empty() {
        println!("⚠️  以下持股為外幣資產，未做匯率換算：{}", skipped_fx.join(", "));
    }

    Ok(())
}
