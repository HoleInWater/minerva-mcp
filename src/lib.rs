use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpRequest {
    pub jsonrpc: String,
    pub id: Option<serde_json::Value>,
    pub method: String,
    pub params: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpResponse {
    pub jsonrpc: String,
    pub id: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<McpError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpError {
    pub code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpTool {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolsListResponse {
    pub tools: Vec<McpTool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpResource {
    pub uri: String,
    pub name: String,
    pub description: String,
    pub mime_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourcesListResponse {
    pub resources: Vec<McpResource>,
}

pub struct McpServer {
    minerva_url: String,
    available_tools: Vec<McpTool>,
    resources: Vec<McpResource>,
}

impl McpServer {
    pub fn new(minerva_url: String) -> Self {
        let available_tools = vec![
            McpTool {
                name: "list_models".to_string(),
                description: "List all available models in Minerva".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {}
                }),
            },
            McpTool {
                name: "chat_complete".to_string(),
                description: "Send a chat completion request to a local LLM".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "model": {
                            "type": "string",
                            "description": "Model ID to use"
                        },
                        "messages": {
                            "type": "array",
                            "description": "Chat messages"
                        },
                        "max_tokens": {
                            "type": "number",
                            "description": "Maximum tokens to generate"
                        },
                        "temperature": {
                            "type": "number",
                            "description": "Sampling temperature"
                        }
                    },
                    "required": ["model", "messages"]
                }),
            },
            McpTool {
                name: "get_model_info".to_string(),
                description: "Get detailed information about a specific model".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "model": {
                            "type": "string",
                            "description": "Model ID"
                        }
                    },
                    "required": ["model"]
                }),
            },
        ];

        let resources = vec![
            McpResource {
                uri: "minerva://models".to_string(),
                name: "Available Models".to_string(),
                description: "List of all available GGUF models".to_string(),
                mime_type: "application/json".to_string(),
            },
            McpResource {
                uri: "minerva://health".to_string(),
                name: "Server Health".to_string(),
                description: "Minerva server health status".to_string(),
                mime_type: "application/json".to_string(),
            },
        ];

        Self {
            minerva_url,
            available_tools,
            resources,
        }
    }

    pub async fn handle_request(&self, request: McpRequest) -> McpResponse {
        match request.method.as_str() {
            "initialize" => self.handle_initialize(request).await,
            "tools/list" => self.handle_tools_list(request).await,
            "tools/call" => self.handle_tools_call(request).await,
            "resources/list" => self.handle_resources_list(request).await,
            "resources/read" => self.handle_resources_read(request).await,
            _ => McpResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id,
                result: None,
                error: Some(McpError {
                    code: -32601,
                    message: format!("Method not found: {}", request.method),
                    data: None,
                }),
            },
        }
    }

    async fn handle_initialize(&self, request: McpRequest) -> McpResponse {
        let result = json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {
                "tools": {},
                "resources": {}
            },
            "serverInfo": {
                "name": "minerva-mcp",
                "version": "0.1.0"
            }
        });

        McpResponse {
            jsonrpc: "2.0".to_string(),
            id: request.id,
            result: Some(result),
            error: None,
        }
    }

    async fn handle_tools_list(&self, request: McpRequest) -> McpResponse {
        let result = json!({
            "tools": self.available_tools
        });

        McpResponse {
            jsonrpc: "2.0".to_string(),
            id: request.id,
            result: Some(result),
            error: None,
        }
    }

    async fn handle_tools_call(&self, request: McpRequest) -> McpResponse {
        let params = request.params.unwrap_or(json!({}));
        let tool_name = params.get("name")
            .and_then(|n| n.as_str())
            .unwrap_or("");

        let arguments = params.get("arguments")
            .cloned()
            .unwrap_or(json!({}));

        let result = match tool_name {
            "list_models" => {
                self.list_models().await
            }
            "chat_complete" => {
                self.chat_complete(arguments).await
            }
            "get_model_info" => {
                self.get_model_info(arguments).await
            }
            _ => json!({
                "error": format!("Unknown tool: {}", tool_name)
            }),
        };

        McpResponse {
            jsonrpc: "2.0".to_string(),
            id: request.id,
            result: Some(result),
            error: None,
        }
    }

    async fn handle_resources_list(&self, request: McpRequest) -> McpResponse {
        let result = json!({
            "resources": self.resources
        });

        McpResponse {
            jsonrpc: "2.0". id: request.idto_string(),
           ,
            result: Some(result),
            error: None,
        }
    }

    async fn handle_resources_read(&self, request: McpRequest) -> McpResponse {
        let params = request.params.unwrap_or(json!({}));
        let uri = params.get("uri")
            .and_then(|u| u.as_str())
            .unwrap_or("");

        let contents = match uri {
            "minerva://models" => self.list_models().await,
            "minerva://health" => self.get_health().await,
            _ => json!({
                "error": format!("Unknown resource: {}", uri)
            }),
        };

        let result = json!({
            "contents": [{
                "uri": uri,
                "mimeType": "application/json",
                "text": contents.to_string()
            }]
        });

        McpResponse {
            jsonrpc: "2.0".to_string(),
            id: request.id,
            result: Some(result),
            error: None,
        }
    }

    async fn list_models(&self) -> serde_json::Value {
        let url = format!("{}/v1/models", self.minerva_url);
        
        match reqwest::get(&url).await {
            Ok(resp) => {
                match resp.json::<serde_json::Value>().await {
                    Ok(data) => data,
                    Err(e) => json!({ "error": e.to_string() })
                }
            }
            Err(e) => json!({ "error": e.to_string() })
        }
    }

    async fn chat_complete(&self, args: serde_json::Value) -> serde_json::Value {
        let url = format!("{}/v1/chat/completions", self.minerva_url);
        
        let client = reqwest::Client::new();
        
        match client.post(&url)
            .json(&args)
            .send()
            .await {
                Ok(resp) => {
                    match resp.json::<serde_json::Value>().await {
                        Ok(data) => data,
                        Err(e) => json!({ "error": e.to_string() })
                    }
                }
                Err(e) => json!({ "error": e.to_string() })
            }
    }

    async fn get_model_info(&self, args: serde_json::Value) -> serde_json::Value {
        let model = args.get("model")
            .and_then(|m| m.as_str())
            .unwrap_or("");

        let url = format!("{}/v1/models/{}", self.minerva_url, model);
        
        match reqwest::get(&url).await {
            Ok(resp) => {
                match resp.json::<serde_json::Value>().await {
                    Ok(data) => data,
                    Err(e) => json!({ "error": e.to_string() })
                }
            }
            Err(e) => json!({ "error": e.to_string() })
        }
    }

    async fn get_health(&self) -> serde_json::Value {
        let url = format!("{}/health", self.minerva_url);
        
        match reqwest::get(&url).await {
            Ok(resp) => {
                match resp.json::<serde_json::Value>().await {
                    Ok(data) => data,
                    Err(e) => json!({ "error": e.to_string() })
                }
            }
            Err(e) => json!({ "error": e.to_string() })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mcp_server_creation() {
        let server = McpServer::new("http://localhost:11434".to_string());
        assert_eq!(server.available_tools.len(), 3);
        assert_eq!(server.resources.len(), 2);
    }

    #[test]
    fn test_tool_names() {
        let server = McpServer::new("http://localhost:11434".to_string());
        let tool_names: Vec<_> = server.available_tools.iter()
            .map(|t| t.name.clone())
            .collect();
        
        assert!(tool_names.contains(&"list_models".to_string()));
        assert!(tool_names.contains(&"chat_complete".to_string()));
        assert!(tool_names.contains(&"get_model_info".to_string()));
    }
}
