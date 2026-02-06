use crate::services::error::{AppResult, AppError};
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
// Use the Pack trait compatible with spl_token::state::Mint
use spl_token::solana_program::program_pack::Pack;
use std::str::FromStr;

#[derive(Debug)]
pub struct TokenSecurityInfo {
    pub mint_authority: Option<String>,
    pub freeze_authority: Option<String>,
    pub supply: u64,
    pub decimals: u8,
}

pub struct SolanaService {
    client: RpcClient,
}

impl SolanaService {
    pub fn new(rpc_url: &str) -> Self {
        Self {
            client: RpcClient::new(rpc_url.to_string()),
        }
    }

    pub async fn get_token_security_info(&self, mint_address: &str) -> AppResult<TokenSecurityInfo> {
        let pubkey = Pubkey::from_str(mint_address)
            .map_err(|_| AppError::BadRequest(format!("Invalid mint address: {}", mint_address)))?;

        // Get Account Data (Async)
        let account = self.client.get_account(&pubkey).await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("RPC Error checking mint: {}", e)))?;

        // Parse Mint State
        let mint = spl_token::state::Mint::unpack(&account.data)
            .map_err(|_| AppError::Internal(anyhow::anyhow!("Failed to unpack Mint data")))?;

        // Use COption from the same source as Mint
        let mint_auth = if let spl_token::solana_program::program_option::COption::Some(pubkey) = mint.mint_authority {
            Some(pubkey.to_string())
        } else {
            None
        };

        let freeze_auth = if let spl_token::solana_program::program_option::COption::Some(pubkey) = mint.freeze_authority {
            Some(pubkey.to_string())
        } else {
            None
        };

        Ok(TokenSecurityInfo {
            mint_authority: mint_auth,
            freeze_authority: freeze_auth,
            supply: mint.supply,
            decimals: mint.decimals,
        })
    }
}
