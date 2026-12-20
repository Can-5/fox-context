use std::io::{BufRead, Write};
use std::sync::{Arc, Mutex};

use crate::db::ContextDb;

pub struct McpServer {
  db: Arc<Mutex<ContextDb>>,
}

impl McpServer {
  pub fn new(db: Arc<Mutex<ContextDb>>) -> Self {
    Self { db }
  }

  pub fn start_stdio(&self) -> Result<(), Box<dyn std::error::Error>> {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();

    // Send MCP server capabilities
    let init_response = serde_json::json!({
      "jsonrpc": "2.0",
      "result": {
        "capabilities": {
          "resources": {},
          "tools": {}
        },
        "serverInfo": {
          "name": "fox-context",
          "version": "0.1.0"
        }
      }
    });
    writeln!(out, "{}", serde_json::to_string(&init_response)?)?;
    out.flush()?;

    for line in stdin.lock().lines() {
      let line = line?;
      let request: serde_json::Value = match serde_json::from_str(&line) {
        Ok(v) => v,
        Err(_) => continue,
      };

      let method = request.get("method").and_then(|m| m.as_str()).unwrap_or("");
      let id = request.get("id").cloned();

      let response = match method {
        "initialize" => serde_json::json!({
          "jsonrpc": "2.0",
          "id": id,
          "result": {
            "capabilities": {
              "resources": {},
              "tools": {}
            },
            "serverInfo": {
              "name": "fox-context",
              "version": "0.1.0"
            }
          }
        }),
        "tools/list" => serde_json::json!({
          "jsonrpc": "2.0",
          "id": id,
          "result": {
            "tools": self.list_tools()
          }
        }),
        "tools/call" => {
          let params = request.get("params").unwrap_or(&serde_json::Value::Null);
          let tool_name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
          match tool_name {
            "fox_context.search_context" => {
              let query = params.get("arguments").and_then(|a| a.get(0).and_then(|v| v.as_str())).unwrap_or("");
              let db = self.db.lock().unwrap();
              let results = db.search_entries(query, 10).unwrap_or_default();
              serde_json::json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                  "content": results.iter().map(|r| serde_json::json!({
                    "type": "text",
                    "text": format!("{} | {} | {}", r.title, r.r#type, r.content.chars().take(200).collect::<String>())
                  })).collect::<Vec<_>>()
                }
              })
            }
            _ => serde_json::json!({
              "jsonrpc": "2.0",
              "id": id,
              "error": { "code": -32601, "message": format!("Method not found: {}", tool_name) }
            })
          }
        }
        _ => serde_json::json!({
          "jsonrpc": "2.0",
          "id": id,
          "error": { "code": -32601, "message": format!("Method not found: {}", method) }
        })
      };

      writeln!(out, "{}", serde_json::to_string(&response)?)?;
      out.flush()?;
    }

    Ok(())
  }

  pub fn list_tools(&self) -> Vec<serde_json::Value> {
    vec![
      serde_json::json!({
        "name": "fox_context.search_context",
        "description": "Search local context history with natural language",
        "inputSchema": {
          "type": "object",
          "properties": {
            "query": { "type": "string", "description": "Search query" }
          },
          "required": ["query"]
        }
      }),
      serde_json::json!({
        "name": "fox_context.read_file",
        "description": "Read a local file",
        "inputSchema": {
          "type": "object",
          "properties": {
            "path": { "type": "string", "description": "File path" }
          },
          "required": ["path"]
        }
      }),
      serde_json::json!({
        "name": "fox_context.list_directory",
        "description": "List directory contents",
        "inputSchema": {
          "type": "object",
          "properties": {
            "path": { "type": "string", "description": "Directory path" }
          },
          "required": ["path"]
        }
      }),
    ]
  }
}