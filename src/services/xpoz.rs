use crate::services::error::{AppResult, AppError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use reqwest::Client;
use reqwest_eventsource::{Event, EventSource};
use futures::stream::StreamExt;
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Tweet {
    pub text: String,
    pub author: Option<String>,
    pub created_at: Option<String>,
    pub likes: Option<i32>,
    pub retweets: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcRequest {
    jsonrpc: String,
    method: String,
    params: Value,
    id: u64,
}

#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    result: Option<Value>,
    error: Option<Value>,
    id: u64,
}

pub struct XpozService {
    api_key: String,
    base_url: String,
    client: Client,
}

impl XpozService {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            base_url: "https://mcp.xpoz.ai/mcp".to_string(),
            client: Client::builder()
                .timeout(Duration::from_secs(30))
                .build()
                .unwrap(),
        }
    }

    /// Search Twitter using Xpoz MCP tool `getTwitterPostsByKeywords`
    /// Search Twitter using Xpoz MCP tool `getTwitterPostsByKeywords`
    pub async fn search_twitter(
        &self,
        query: &str,
        limit: usize,
    ) -> AppResult<Vec<Tweet>> {
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }

        println!("DEBUG: Starting Async Search for: {}", query);

        // Step 1: Initiate Operation
        let init_args = serde_json::json!({
            "query": query,
            "limit": limit
        });
        
        let init_response = self.call_tool("getTwitterPostsByKeywords", init_args).await?;
        
        println!("DEBUG: Init Response Items: {:?}", init_response);

        // Parse initial response to get operationId
        // Expecting a text content which is a JSON string containing "operationId"
        let mut operation_id = None;
        let id_regex = regex::Regex::new(r#"(?:operationId|progressToken)["\s:]+((?:op_)[\w_]+)"#).unwrap();

        for item in init_response {
            if let Some(text) = item.get("text").and_then(|t| t.as_str()) {
                println!("DEBUG: Parsing Text Content: {}", text);
                
                // Try JSON Parse
                if let Ok(json) = serde_json::from_str::<Value>(text) {
                     println!("DEBUG: Parsed JSON: {:?}", json);
                     if let Some(op_id) = json.get("operationId").and_then(|s| s.as_str()) {
                         operation_id = Some(op_id.to_string());
                     } else if let Some(prog) = json.get("progressToken").and_then(|s| s.as_str()) {
                         operation_id = Some(prog.to_string());
                     }
                }
                
                // Fallback: Regex extraction if JSON fails or ID not found
                if operation_id.is_none() {
                    if let Some(caps) = id_regex.captures(text) {
                        if let Some(match_str) = caps.get(1) {
                             operation_id = Some(match_str.as_str().to_string());
                             println!("DEBUG: Extracted ID via Regex: {}", match_str.as_str());
                        }
                    }
                }
            }
        }

        let operation_id = operation_id.ok_or_else(|| 
            AppError::Internal(anyhow::anyhow!("Failed to extract operationId from Xpoz response"))
        )?;

        println!("DEBUG: Operation Started. ID: {}", operation_id);

        // Step 2: Poll for Completion
        let mut attempts = 0;
        loop {
            tokio::time::sleep(Duration::from_secs(2)).await; // Wait before polling
            attempts += 1;
            if attempts > 30 {
                return Err(AppError::Internal(anyhow::anyhow!("Timeout polling operation status")));
            }

            let status_args = serde_json::json!({
                "operationId": operation_id
            });

            let status_response = self.call_tool("checkOperationStatus", status_args).await?;
            
            // Parse Status
            // Response content text JSON: { "status": "succeeded", "results": [ ... ] }
            for item in status_response {
                if let Some(text) = item.get("text").and_then(|t| t.as_str()) {
                     if let Ok(json) = serde_json::from_str::<Value>(text) {
                         let status = json.get("status").and_then(|s| s.as_str()).unwrap_or("unknown");
                         println!("DEBUG: Operation Status: {}", status);
                         
                         if status == "succeeded" || status == "completed" {
                             // SUCCESS! Extract results
                             // Results might be under "results" or "data"
                             let raw_results = json.get("results").or(json.get("data"));
                             
                             if let Some(results) = raw_results {
                                 // Check if it's already a list of tweets
                                 if let Ok(tweets) = serde_json::from_value::<Vec<Tweet>>(results.clone()) {
                                     return Ok(tweets);
                                 } 
                                 // Or maybe it's paginated? { "items": [...] }
                                 if let Some(items) = results.get("items") {
                                      if let Ok(tweets) = serde_json::from_value::<Vec<Tweet>>(items.clone()) {
                                          return Ok(tweets);
                                      }
                                 }
                             }
                             // If we can't parse tweets, return empty or error?
                             // Let's debug print
                             println!("DEBUG: Failed to parse tweets from results: {:?}", raw_results);
                             return Ok(Vec::new()); // Return empty rather than error for now
                         } else if status == "failed" || status == "error" {
                             return Err(AppError::Internal(anyhow::anyhow!("Remote Operation Failed: {:?}", json)));
                         }
                         // If "running" or "pending", continue loop
                     }
                }
            }
        }
    }

    /// Generic MCP Tool Call using Direct POST + SSE Response
    async fn call_tool(&self, name: &str, args: Value) -> AppResult<Vec<Value>> {
        let call_req = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            method: "tools/call".to_string(),
            params: serde_json::json!({
                "name": name,
                "arguments": args
            }),
            id: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64,
        };

        let mut event_source = EventSource::new(
            self.client.post(&self.base_url)
                .header("Authorization", format!("Bearer {}", self.api_key))
                .header("Accept", "text/event-stream, application/json")
                .header("Content-Type", "application/json")
                .json(&call_req)
        ).map_err(|e| AppError::Internal(anyhow::anyhow!("Failed to create EventSource: {}", e)))?;

        let mut content = Vec::new();
        let mut received_response = false;

        while let Some(event) = event_source.next().await {
            match event {
                Ok(Event::Open) => continue,
                Ok(Event::Message(message)) => {
                    if message.event == "message" {
                         if let Ok(json_res) = serde_json::from_str::<JsonRpcResponse>(&message.data) {
                             received_response = true;
                             if let Some(err) = json_res.error {
                                 return Err(AppError::Internal(anyhow::anyhow!("MCP Error: {:?}", err)));
                             }
                             if let Some(result) = json_res.result {
                                 if let Some(arr) = result.get("content").and_then(|c| c.as_array()) {
                                     content = arr.clone();
                                 }
                             }
                             event_source.close();
                             break;
                         }
                    }
                },
                Err(e) => {
                     // Check if it's a stream close error or actual error
                     println!("DEBUG: Tool Call SSE Error: {}", e);
                     break; 
                }
            }
        }
        
        if !received_response {
             return Err(AppError::Internal(anyhow::anyhow!("No valid MCP response received for {}", name)));
        }

        Ok(content)
    }
}

