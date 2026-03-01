use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::post,
    Json, Router,
};
use minerva_mcp::McpServer;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Clone)]
struct AppState {
    mcp_server: Arc<RwLock<McpServer>>,
}

#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcRequest {
    jsonrpc: String,
    id: Option<serde_json::Value>,
    method: String,
    params: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    id: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<serde_json::Value>,
}

async fn handle_mcp(
    State(state): State<AppState>,
    Json(request): Json<JsonRpcRequest>,
) -> Result<Json<JsonRpcResponse>, StatusCode> {
    let server = state.mcp_server.read().await;
    
    let response = server.handle_request(minerva_mcp::McpRequest {
        jsonrpc: request.jsonrpc,
        id: request.id,
        method: request.method,
        params: request.params,
    }).await;

    Ok(Json(JsonRpcResponse {
        jsonrpc: response.jsonrpc,
        id: response.id,
        result: response.result,
        error: response.error.map(|e| {
            serde_json::to_value(e).unwrap_or_default()
        }),
    }))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .init();

    let minerva_url = std::env::var("MINERVA_URL")
        .unwrap_or_else(|_| "http://localhost:11434".to_string());

    tracing::info!("Starting Minerva MCP server...");
    tracing::info!("Connecting to Minerva at: {}", minerva_url);

    let mcp_server = McpServer::new(minerva_url);
    let state = AppState {
        mcp_server: Arc::new(RwLock::new(mcp_server)),
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/mcp", post(handle_mcp))
        .layer(cors)
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 8765));
    tracing::info!("MCP server listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
