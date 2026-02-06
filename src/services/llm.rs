use crate::services::error::{AppResult, AppError};
use serde::{Deserialize, Serialize};
use reqwest::Client;
use serde_json::json;

#[derive(Debug, Serialize, Deserialize)]
pub struct AlphaAnalysis {
    pub decision: String, // BUY or PASS
    pub confidence: i32,  // 0-100
    pub reasoning: String,
}

pub struct LLMService {
    client: Client,
    pub api_key: String,  // Made public for Sentinel module
    pub model: String,    // Made public for Sentinel module
}

impl LLMService {
    pub fn new(api_key: String, model: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            model,
        }
    }

    pub async fn analyze_token(
        &self,
        symbol: &str,
        name: &str,
        safety_score: i32,
        sentiment: Option<String>,
        tweet_count: Option<i32>,
    ) -> AppResult<AlphaAnalysis> {
        let system_prompt = "You are a crypto narrative expert and 'degen' trader. \
            Your job is to analyze if a token has a catchy name, ticker, or 'vibe' that could make it go viral, \
            while strictly considering technical safety and social sentiment. \
            \
            Rules: \
            1. If Safety Score < 50, AUTO-PASS (Safety is priority). \
            2. If Social Sentiment is NEGATIVE, PASS (Do not fight the crowd). \
            3. If Social Sentiment is POSITIVE and Safety >= 50, this is a STRONG BUY signal. \
            4. If no Social Data, rely on Name/Symbol uniqueness. \
            5. If Name is generic (e.g. 'AI Grok 2', 'Pepe 2.0') be skeptical. \
            \
            Output ONLY JSON in this format: \
            { \"decision\": \"BUY\" | \"PASS\", \"confidence\": <0-100 integer>, \"reasoning\": \"<short explanation>\" }";

        let sentiment_str = sentiment.unwrap_or("UNKNOWN".to_string());
        let count_str = tweet_count.map(|c| c.to_string()).unwrap_or("0".to_string());

        let user_prompt = format!(
            "Analyze this token:\nSymbol: {}\nName: {}\nSafety Score: {}\nSocial Sentiment: {}\nTweet Count: {}",
            symbol, name, safety_score, sentiment_str, count_str
        );

        if self.model.starts_with("gemini") {
            // ============================================
            // GOOGLE GEMINI IMPL
            // ============================================
            let url = format!(
                "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}", 
                self.model, self.api_key
            );

            // Gemini expects "parts" in "contents"
            // And we can enforce JSON via generationConfig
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
                .map_err(|e| AppError::Internal(anyhow::anyhow!("Gemini Reqwest error: {}", e)))?;

            if !response.status().is_success() {
                 let status = response.status();
                 let text = response.text().await.unwrap_or_default();
                 return Err(AppError::Internal(anyhow::anyhow!("Gemini API Error {}: {}", status, text)));
            }
            
            let response_json: serde_json::Value = response.json().await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("Gemini JSON Parse error: {}", e)))?;
            
            // Extract content: candidates[0].content.parts[0].text
            let content_str = response_json["candidates"][0]["content"]["parts"][0]["text"]
                .as_str()
                .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Gemini response missing content field")))?;
                
            let analysis: AlphaAnalysis = serde_json::from_str(content_str)
                .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to parse Gemini Output JSON: {}", e)))?;

            Ok(analysis)

        } else {
            // ============================================
            // OPENAI IMPL
            // ============================================
            let request_body = json!({
                "model": self.model,
                "messages": [
                    { "role": "system", "content": system_prompt },
                    { "role": "user", "content": user_prompt }
                ],
                "response_format": { "type": "json_object" }
            });

            let response = self.client.post("https://api.openai.com/v1/chat/completions")
                .header("Authorization", format!("Bearer {}", self.api_key))
                .header("Content-Type", "application/json")
                .json(&request_body)
                .send()
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("LLM Reqwest error: {}", e)))?;

            if !response.status().is_success() {
                 let status = response.status();
                 let text = response.text().await.unwrap_or_default();
                 return Err(AppError::Internal(anyhow::anyhow!("LLM API Error {}: {}", status, text)));
            }

            let response_json: serde_json::Value = response.json().await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("LLM JSON Parse error: {}", e)))?;

            // Extract content from choice
            let content_str = response_json["choices"][0]["message"]["content"]
                .as_str()
                .ok_or_else(|| AppError::Internal(anyhow::anyhow!("LLM response missing content field")))?;

            let analysis: AlphaAnalysis = serde_json::from_str(content_str)
                .map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to parse LLM Output JSON: {}", e)))?;

            Ok(analysis)
        }
    }
}
