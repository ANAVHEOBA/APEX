use crate::services::error::{AppResult, AppError};
use serde::{Deserialize, Serialize};
use sqlx::{Pool, MySql};
use sha2::{Sha256, Digest};

#[derive(Debug, Serialize, Deserialize)]
pub struct ProofOfThought {
    pub mint_address: String,
    pub decision: String,
    pub confidence: i32,
    pub reasoning: String,
    pub timestamp: String,
    pub proof_hash: String, // SHA256(decision + confidence + reasoning + timestamp)
}

pub struct GhostService;

impl GhostService {
    pub async fn get_proof(pool: &Pool<MySql>, mint_address: &str) -> AppResult<ProofOfThought> {
        // Fetch the ALPHA decision from audit_reports
        // We assume the latest decision is the one we want.
        let row = sqlx::query!(
            r#"
            SELECT alpha_decision, alpha_confidence, alpha_reasoning, audited_at as "audited_at!"
            FROM audit_reports
            WHERE mint_address = ? AND alpha_decision IS NOT NULL
            ORDER BY audited_at DESC
            LIMIT 1
            "#,
            mint_address
        )
        .fetch_optional(pool)
        .await
        .map_err(AppError::DatabaseError)?;

        let row = row.ok_or_else(|| AppError::NotFound(format!("No thought process found for token {}", mint_address)))?;

        let decision = row.alpha_decision.unwrap_or_default();
        let confidence = row.alpha_confidence.unwrap_or(0);
        let reasoning = row.alpha_reasoning.unwrap_or_default();
        let timestamp = row.audited_at.to_rfc3339();

        // Generate Cryptographic Proof
        let mut hasher = Sha256::new();
        hasher.update(format!("{}{}{}{}", decision, confidence, reasoning, timestamp));
        let hash_result = hasher.finalize();
        let proof_hash = hex::encode(hash_result);

        Ok(ProofOfThought {
            mint_address: mint_address.to_string(),
            decision,
            confidence,
            reasoning,
            timestamp,
            proof_hash,
        })
    }
}
