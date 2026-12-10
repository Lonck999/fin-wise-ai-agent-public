> **公開版**：此 repo 為作品展示用的公開版本，已移除環境設定檔、內部伺服器位址、帳號密碼、個資與內部文件，API 位址改以 `api.example.com` 代替，不保留原始 git 歷史，因此無法直接連線執行。

# fin-wise-ai-agent：個人財務管理 AI Agent 系統

四個職能 Agent 協同運作的長期財務管理系統。輸入每月收支，系統自動做資金分配、追蹤投資、產生財務報表、並訂製長中短期規劃。

---

## 四個職能 Agent

| Agent | 職能 | 觸發時機 |
|-------|------|---------|
| **1 財務分配** | 詢問當月收入，計算各桶分配（投資/消費/儲蓄/備用金） | 每月 5 號 |
| **2 投資** | 更新投資組合、追蹤績效、檢視保險保障 | 隨時 |
| **3 會計** | 產生月度損益表、資產負債表、現金流量表 | 月底 / 季底 |
| **4 規劃** | 訂製短中長期目標、退休試算、追蹤進度 | 季度 / 重大決策前 |

---

## 使用流程

### 每月固定流程

```
月 5 號：載入 1_分配/1_月度收入分配.md → Agent 詢問收入 → 輸出分配建議
月底：   載入 3_會計/3-1_月度結算.md    → 彙整支出 → 產生月報
```

### 隨時可做

```
投資異動：載入 2_投資/2-1_投資組合追蹤.md → 更新組合快照
保險檢視：載入 2_投資/2-2_保險檢視.md     → 分析保障缺口
```

### 季度規劃

```
每季初：載入 4_規劃/4-規劃總覽.md → 檢視目標進度 → 更新規劃書
```

---

## Setup

### 1. 安裝 Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://api.example.com | sh
```

### 2. 編譯 CLI 工具

```bash
cargo build --release
```

### 3. 初次設定

```bash
./target/release/fin-wise setup
```

這會：
- 產生 `config.json`（含 `base_dir`）
- 建立 `data/` 與 `reports/` 子目錄
- 驗證 `reference_data.json` 是否存在

---

## 目錄結構

```
fin-wise-ai-agent/
├── 1_分配/                    # Agent 1 指令
├── 2_投資/                    # Agent 2 指令
├── 3_會計/                    # Agent 3 指令
├── 4_規劃/                    # Agent 4 指令
├── data/
│   ├── monthly/               # 月度收入記錄（{YYYYMM}_income.json）
│   ├── portfolio/             # 投資組合快照（{YYYYMM}_snapshot.json）
│   ├── insurance/             # 保單清單（policies.json）
│   └── goals/                 # 財務目標（{goal_id}.json）
├── reports/
│   ├── monthly/               # 月報
│   ├── quarterly/             # 季報
│   └── annual/                # 年報
├── src/                       # Rust 原始碼
├── Cargo.toml
├── reference_data.json        # 台灣金融基礎參考數據
└── config.json                # 路徑設定
```

---

## 注意事項

- 本系統提供的財務建議**僅供參考**，重大決策請諮詢專業財務顧問。
- 個人財務資料僅存於本地，不上傳任何外部服務。
- 稅率、費率等法規數據需定期更新，請確認 `reference_data.json` 為最新版本。
- 歷史月份的 JSON 為唯讀記錄，不應覆蓋或刪除。
