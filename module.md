  Total Modules Needed: 7


  Here is the file structure layout for src/modules/:


   1. `auth` (Standard System)
       * Purpose: Admin login for you to access the dashboard/control panel.
       * Files: controller.rs (login), model.rs (user/admin), services.rs (jwt).


   2. `alpha` (The CEO)
       * Purpose: Stores strategy configurations and the final "Decision" objects that link everything together.
       * Files: model.rs (StrategyConfig, Decision), controller.rs (update params).


   3. `scout` (Market Analyst)
       * Purpose: Manages the list of "Discovered Tokens" and their raw market metrics (Volume, Liquidity).
       * Files: model.rs (TokenCandidate, MarketSnapshot), crud.rs (save_token).


   4. `auditor` (Security/Risk)
       * Purpose: Stores "Audit Reports" and risk scores for specific tokens.
       * Files: model.rs (AuditReport, RiskScore), interface.rs (verify_token).


   5. `sentinel` (Social Intelligence)
       * Purpose: Stores "Sentiment Analysis" results and social signals (e.g., tweet counts, narrative keywords).
       * Files: model.rs (SentimentLog, NarrativeTrend).


   6. `sniper` (Execution)
       * Purpose: Manages "Orders", "Swaps", and Wallet state (balances).
       * Files: model.rs (SwapOrder, TransactionHistory), controller.rs (manual_override).


   7. `ghost` (Privacy/Memory)
       * Purpose: Stores the "Reasoning Traces" (the JSON logs explaining why a decision was made) and cryptographic proofs.
       * Files: model.rs (ReasoningTrace, ProofHash), crud.rs (log_event).

  ---

  Services (Shared Infrastructure)
  These go in `src/services/` and are used by the modules above.


   1. `solana.rs` (Wraps Helius/RPC connections)
   2. `jupiter.rs` (Wraps Jupiter Swap API)
   3. `llm_core.rs` (Wraps OpenAI/Rig for Alpha & Sentinel reasoning)
   4. `rugcheck.rs` (Wraps security APIs for Auditor)
   5. `database.rs` (PostgreSQL connection pool)