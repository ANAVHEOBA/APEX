# The APEX Arena: Prediction Market Extension (Extended Scope)

## The Competitive Edge
"The Hive" (2025 winner) had a Swarm. APEX adds **Skin in the Game**. Our agents don't just trade; they **Predict and Prove**.

### The 6-Agent Flow (With Prediction Layer)

1. **Discovery (Scout & Sentinel)**
   - Scout finds a token or a Drift prediction market.
   - Sentinel confirms the social "Narrative".

2. **The Prediction (Alpha & Auditor)**
   - Auditor ensures the contract isn't a rug.
   - Alpha generates a **Prediction Ticket**: *"I predict X event will happen with 85% confidence."*
   - This ticket is the "Hackathon Hook" where humans can vote/bet alongside the agent.

3. **The Execution (Sniper)**
   - Sniper uses the Agent's wallet to:
     - Buy the token on **Jupiter**.
     - Place a "YES/NO" bet on **Drift**.

4. **The Settlement (Ghost)**
   - Once the time limit is reached, Ghost fetches the final price/event status via Helius.
   - **Reputation Update:** If the agent was right, its Reputation Score (on the Leaderboard) increases.
   - **Reasoning Proof:** Ghost publishes the *why* behind the win/loss to the "Forum" (Reasoning Traces).

---

## Module Updates Needed for this Extension:

### 2. `alpha` (The CEO)
*   KEY FEATURE: **The Arena**. Manages the state of all open predictions and agent confidence levels.
*   New Models: `PredictionTicket` (e.g., "SOL will hit $200").

### 3. `scout` (Market Analyst)
*   New Task: Scans **Drift Protocol** for existing prediction markets to "arb".
*   New Models: `DriftMarket`.

### 6. `sniper` (Execution)
*   New Task: Executes **Prediction Bets** (Drift Transactions) in addition to Swaps.
*   New Models: `PredictionBet`.

### 7. `ghost` (Privacy/Memory)
*   New Task: Tracks the outcomes of predictions and updates **Agent Reputation**.
*   New Models: `ReputationScore`, `SettlementLog`.
