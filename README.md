# 🧠 APEX: Autonomous AI Agent "The Hive"

**APEX** is a high-performance, autonomous crypto trading agent built in **Rust**. 
It creates a "Hive Mind" architecture where specialized modules collaborate to discover, analyze, verify, and trade Solana tokens autonomously.

> 🏆 **Designed for the Solana ecosystem.**

---

## 🐝 The Hive Architecture

APEX is composed of 6 specialized autonomous modules that loop concurrently:

| Module | Role | Description |
|--------|------|-------------|
| **🔭 Scout** | *Discovery* | Polls DexScreener to find new, trending, or high-volume token pairs. Filters spam instantly. |
| **🛡️ Auditor** | *Security* | Performs deep safety checks (RugCheck) to ensure tokens are not scams (Mintable, Freezable, LP Locked). |
| **📡 Sentinel** | *Intelligence* | Scans X/Twitter using **MCP (Xpoz)** to analyze social sentiment (Hype, Community Strength) via Gemini AI. |
| **🧠 Alpha** | *Decision* | The Brain. Synthesizes Safety + Sentiment + data to make a "BUY" or "PASS" decision using LLMs. |
| **👻 Ghost** | *Transparency* | "Proof of Thought". Cryptographically hashes AI reasoning to provide public transparency for every trade. |
| **🔫 Sniper** | *Execution* | High-speed execution engine using **Jupiter Swap** to enter/exit trades with optimal routing. |

---

## ⚡ Features

- **Full Autonomy:** No human intervention required.
- **MCP Integration:** Uses the Model Context Protocol to fetch real-time social data.
- **LLM Reasoning:** Uses Gemini 2.0 Flash (or OpenAI) to understand *narratives*, not just charts.
- **Safety First:** Strict filtering rules (e.g., Safety Score < 50 = Auto-Pass).
- **Proof of Thought:** Every trade decision is verifiable via the Ghost API.

---

## 🛠️ Setup & Installation

### Prerequisites
- Rust (latest stable)
- MySQL 8.0+
- Solana Wallet (Private Key)

### 1. Clone & Config
```bash
git clone https://github.com/yourusername/apex.git
cd apex
cp .env.example .env
```

### 2. Configure Environment (.env)
Fill in your keys in `.env`:
```ini
DATABASE_URL=mysql://user:pass@localhost:3306/apex
SOLANA_RPC_URL=https://api.mainnet-beta.solana.com
WALLET_PRIVATE_KEY=[1,2,3...]
LLM_API_KEY=your_gemini_or_openai_key
XPOZ_API_KEY=your_xpoz_key
SNIPER_ENABLED=true
```

### 3. Database Migration
Initialize the database schema:
```bash
sqlx database create
sqlx migrate run
```

---

## 🚀 Usage

### Run the Agent
Start the backend server and all background workers:
```bash
cargo run
```
*The agent will immediately start the Scout -> Auditor -> Sentinel -> Alpha loop.*

### API Endpoints
- `GET /health` - Health check
- `GET /ghost/proofs/{mint}` - Get Proof of Thought for a trade

---

## 🧪 Testing

APEX includes a comprehensive integration test suite.

### Run All Tests
```bash
cargo test
```

### verify the "Hive" (Full Pipeline)
Runs a simulation of the entire life-cycle (Token Discovery -> buy Execution):
```bash
cargo test --test full_pipeline_test -- --nocapture
```

### Verify Social Intelligence
Tests the MCP connection to X/Twitter and Sentiment Analysis:
```bash
cargo test --test sentinel_integration -- --nocapture
```

### Verify Transparency
Tests the Ghost module's cryptographic proofs:
```bash
cargo test --test ghost_integration -- --nocapture
```

---

## 📂 Project Structure

```
src/
├── app.rs              # App setup & Worker spawning
├── main.rs             # Entry point
├── config/             # Env & DB config
├── modules/
│   ├── scout/          # Token Discovery
│   ├── auditor/        # Safety Checks
│   ├── sentinel/       # Social Signals (MCP)
│   ├── alpha/          # Decision Engine (LLM)
│   ├── sniper/         # Jupiter Execution
│   └── ghost/          # Transparency API
└── services/           # External APIs (Solana, LLM, Xpoz, Database)
```

---

## 🛡️ License
MIT
