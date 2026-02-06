use crate::services::error::{AppResult, AppError};
use serde::{Deserialize, Serialize};
use reqwest::Client;
use serde_json::json;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SentimentResult {
    pub sentiment: String, // POSITIVE, NEUTRAL, NEGATIVE
    pub confidence: i32,   // 0-100
    pub reasoning: String,
}

pub struct SentimentAnalysisService {
    api_key: String,
    model: String,
    client: Client,
}

impl SentimentAnalysisService {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            model: "gemini-2.0-flash".to_string(), // Default or config
            client: Client::new(),
        }
    }

    pub async fn analyze_batch(&self, tweets: &[String]) -> AppResult<SentimentResult> {
        if tweets.is_empty() {
            return Ok(SentimentResult {
                sentiment: "NEUTRAL".to_string(),
                confidence: 0,
                reasoning: "No tweets to analyze".to_string(),
            });
        }

        // Prepare prompt for Gemini
        let tweets_text = tweets.join("\n---\n");
        
        let system_prompt = "You are a crypto sentiment analyst. Analyze the following tweets and determine the overall sentiment. \
            Return ONLY a JSON object in this format: \
            { \"sentiment\": \"POSITIVE\" | \"NEUTRAL\" | \"NEGATIVE\", \"confidence\": <0-100>, \"reasoning\": \"brief explanation (max 50 words)\" }";

        let user_prompt = format!(
            "Analyze sentiment for these tweets about a crypto token:\n\n{}\n\nProvide overall sentiment.",
            tweets_text
        );

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            self.model, self.api_key
        );

        let request_body = json!({
            "contents": [{
                "parts": [{ "text": format!("{}\n\n{}", system_prompt, user_prompt) }]
            }],
            "generationConfig": {
                "responseMimeType": "application/json"
            }
        });

        let response = self.client.post(&url)
            .header("Content-Type", "application/json")
            .json(&request_body)
            .send()
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Gemini API error: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(AppError::Internal(anyhow::anyhow!(
                "Gemini API Error {}: {}",
                status,
                text
            )));
        }

        let response_json: serde_json::Value = response.json().await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Gemini JSON Parse error: {}", e)))?;

        let content_str = response_json["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Gemini response missing content field")))?;

        let sentiment: SentimentResult = serde_json::from_str(content_str)
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to parse Gemini Output JSON: {}", e)))?;

        Ok(sentiment)
    }
}
