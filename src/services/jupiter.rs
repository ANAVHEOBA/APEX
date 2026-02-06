use crate::services::error::{AppResult, AppError};
use serde::{Deserialize, Serialize};
use reqwest::Client;
use solana_sdk::signature::Signer;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct QuoteResponse {
    #[serde(rename = "inputMint")]
    pub input_mint: String,
    #[serde(rename = "inAmount")]
    pub in_amount: String,
    #[serde(rename = "outputMint")]
    pub output_mint: String,
    #[serde(rename = "outAmount")]
    pub out_amount: String,
    #[serde(rename = "priceImpactPct")]
    pub price_impact_pct: Option<String>,
}

pub struct JupiterService {
    client: Client,
    base_url: String,
}

impl JupiterService {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            base_url: "https://quote-api.jup.ag/v6".to_string(),
        }
    }

    /// Get a quote from Jupiter for swapping tokens
    /// 
    /// # Arguments
    /// * `input_mint` - The mint address of the token to swap from
    /// * `output_mint` - The mint address of the token to swap to
    /// * `amount` - The amount to swap (in smallest unit, e.g., lamports for SOL)
    pub async fn get_quote(
        &self,
        input_mint: &str,
        output_mint: &str,
        amount: u64,
    ) -> AppResult<QuoteResponse> {
        let url = format!(
            "{}/quote?inputMint={}&outputMint={}&amount={}&slippageBps=50",
            self.base_url, input_mint, output_mint, amount
        );

        let response = self.client.get(&url)
            .send()
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Jupiter API error: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(AppError::Internal(anyhow::anyhow!(
                "Jupiter API returned {}: {}",
                status,
                text
            )));
        }

        let quote: QuoteResponse = response.json().await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to parse Jupiter response: {}", e)))?;

        Ok(quote)
    }

    /// Execute a swap by getting a transaction from Jupiter and submitting it to Solana
    /// 
    /// # Arguments
    /// * `quote` - The quote response from get_quote
    /// * `wallet_keypair` - The wallet keypair to sign the transaction
    /// * `rpc_client` - Solana RPC client to submit the transaction
    pub async fn execute_swap(
        &self,
        quote: &QuoteResponse,
        wallet_keypair: &solana_sdk::signature::Keypair,
        rpc_client: &solana_client::nonblocking::rpc_client::RpcClient,
    ) -> AppResult<String> {
        use serde_json::json;
        use solana_sdk::transaction::Transaction;
        use base64::Engine;

        // Step 1: Get serialized transaction from Jupiter
        let swap_request = json!({
            "quoteResponse": quote,
            "userPublicKey": wallet_keypair.pubkey().to_string(),
            "wrapAndUnwrapSol": true,
            "dynamicComputeUnitLimit": true,
            "prioritizationFeeLamports": "auto"
        });

        let swap_url = format!("{}/swap", self.base_url);
        let response = self.client.post(&swap_url)
            .json(&swap_request)
            .send()
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Jupiter swap API error: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(AppError::Internal(anyhow::anyhow!(
                "Jupiter swap endpoint failed {}: {}",
                status,
                text
            )));
        }

        let swap_response: serde_json::Value = response.json().await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to parse swap response: {}", e)))?;

        let swap_transaction_b64 = swap_response["swapTransaction"]
            .as_str()
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Missing swapTransaction in response")))?;

        // Step 2: Deserialize transaction
        let transaction_bytes = base64::engine::general_purpose::STANDARD
            .decode(swap_transaction_b64)
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to decode transaction: {}", e)))?;

        let mut transaction: Transaction = bincode::deserialize(&transaction_bytes)
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to deserialize transaction: {}", e)))?;

        // Step 3: Sign transaction
        transaction.sign(&[wallet_keypair], transaction.message.recent_blockhash);

        // Step 4: Send transaction
        let signature = rpc_client
            .send_and_confirm_transaction(&transaction)
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Transaction failed: {}", e)))?;

        Ok(signature.to_string())
    }
}
