use crate::services::error::{AppResult, AppError};
use serde::Deserialize;
use reqwest::Client;

#[derive(Debug, Deserialize)]
pub struct RugCheckResponse {
    pub score: u32,
    pub tokenProgram: String,
    pub tokenType: String,
    pub risks: Vec<RugRisk>,
    pub fileMeta: Option<FileMeta>,
}

#[derive(Debug, Deserialize)]
pub struct RugRisk {
    pub name: String,
    pub value: String,
    pub level: String,
    pub score: u32,
}

#[derive(Debug, Deserialize)]
pub struct FileMeta {
    pub mutable: bool,
}

pub struct RugCheckService {
    client: Client,
    base_url: String,
}

impl RugCheckService {
    pub fn new(base_url: String) -> Self {
        Self {
            client: Client::new(),
            base_url,
        }
    }

    pub async fn fetch_report(&self, mint_address: &str) -> AppResult<RugCheckResponse> {
        let url = format!("{}/tokens/{}/report", self.base_url, mint_address);
        
        let response = self.client.get(&url)
            .send()
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("RugCheck API Reqwest error: {}", e)))?;

        if !response.status().is_success() {
             return Err(AppError::Internal(anyhow::anyhow!("RugCheck API error: {}", response.status())));
        }

        let report: RugCheckResponse = response.json().await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("RugCheck JSON parse error: {}", e)))?;

        Ok(report)
    }
}
