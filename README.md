# Minerva MCP Server

Model Context Protocol (MCP) server implementation for Minerva local LLM server.

## Overview

This extension adds MCP protocol support to Minerva, allowing AI agents like Claude, Cursor, and OpenCode to natively connect to local LLMs served by Minerva.

## Features

- Full MCP specification v1.0 support
- List available models via MCP
- Stream chat completions via MCP
- Resource browsing for model metadata
- Tool calling support for function execution

## Quick Start

### Server Mode

```bash
# Start MCP server on port 8765
cargo run --example mcp_server

# Or use the built-in command
minerva mcp --port 8765
```

### Configure in Claude Desktop

Add to `~/Library/Application Support/Claude/claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "minerva": {
      "command": "path/to/minerva-mcp",
      "args": ["--port", "8765"]
    }
  }
}
```

### Configure in Cursor

Settings → Features → Integrations → Add MCP Server

## MCP Endpoints

| Method | Description |
|--------|-------------|
| `tools/list` | List available tools |
| `tools/call` | Execute a tool |
| `resources/list` | List model resources |
| `resources/read` | Read model metadata |

## Tools

### chat_complete

```json
{
  "name": "chat_complete",
  "description": "Send a chat completion request to Minerva",
  "inputSchema": {
    "type": "object",
    "properties": {
      "model": { "type": "string", "description": "Model ID" },
      "messages": { "type": "array", "description": "Chat messages" },
      "max_tokens": { "type": "number" },
      "temperature": { "type": "number" }
    }
  }
}
```

### list_models

```json
{
  "name": "list_models", 
  "description": "List all available models"
}
```

## Architecture

```
┌─────────────┐     MCP      ┌─────────────┐    OpenAI    ┌─────────────┐
│   Claude    │ ───────────► │  MCP Server │ ───────────► │  Minerva    │
│   Cursor    │              │   (Rust)    │              │   (Rust)    │
│   OpenCode  │ ◄────────── │             │ ◄────────── │             │
└─────────────┘              └─────────────┘              └─────────────┘
```

## Example Usage

```rust
use minerva_mcp::{McpServer, McpClient};

let client = McpClient::connect("localhost:8765").await?;

// List models
let models = client.list_tools().await?;

// Chat with local model
let response = client.call_tool("chat_complete", json!({
    "model": "llama-2-7b",
    "messages": [
        {"role": "user", "content": "Hello!"}
    ]
})).await?;

println!("{}", response);
```

## Integration with Minerva

This MCP server connects to Minerva's existing OpenAI-compatible API:

```bash
# Minerva running on 11434
minerva serve

# MCP server connecting to Minerva
minerva-mcp --minerva-url http://localhost:11434
```

## Why MCP?

The Model Context Protocol is becoming the standard for:
- AI agent tool use
- Cross-platform AI integrations
- Standardized model access

Adding MCP to Minerva makes it compatible with the entire AI agent ecosystem!

## License

MIT
