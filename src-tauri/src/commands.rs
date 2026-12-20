use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::State;
use tokio::sync::Mutex;

use crate::db::ContextDb;
use crate::mcp::McpServer;

pub struct AppState {
  pub db: Arc<Mutex<ContextDb>>,
  pub mcp: Arc<Mutex<Option<McpServer>>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Settings {
  pub ollama_url: String,
  pub ollama_model: String,
  pub watch_dirs: Vec<String>,
  pub exclude_dirs: Vec<String>,
  pub telemetry_enabled: bool,
}

impl Default for Settings {
  fn default() -> Self {
    Self {
      ollama_url: "http://localhost:11434".to_string(),
      ollama_model: "nomic-embed-text".to_string(),
      watch_dirs: vec!["/home".to_string()],
      exclude_dirs: vec![".git".to_string(), "node_modules".to_string(), ".cache".to_string()],
      telemetry_enabled: false,
    }
  }
}

#[tauri::command]
pub fn health_check() -> Result<String, String> {
  Ok("FoxContext is running — zero telemetry, local-first".to_string())
}

#[tauri::command]
pub fn get_settings(_state: State<'_, AppState>) -> Result<Settings, String> {
  // Settings stored locally; default for now
  Ok(Settings::default())
}

#[tauri::command]
pub fn save_settings(_settings: Settings) -> Result<(), String> {
  // Persist to local file (not implemented in v0.1.0)
  Ok(())
}

#[tauri::command]
pub fn search_context(
  query: String,
  state: State<'_, AppState>,
) -> Result<Vec<crate::db::ContextEntry>, String> {
  let db = state.db.lock().map_err(|e| e.to_string())?;
  db.search_entries(&query, 50).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_context_history(
  state: State<'_, AppState>,
) -> Result<Vec<crate::db::ContextEntry>, String> {
  let db = state.db.lock().map_err(|e| e.to_string())?;
  db.list_entries(100).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_mcp_servers(
  state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
  let mcp = state.mcp.lock().map_err(|e| e.to_string())?;
  match &*mcp {
    Some(server) => Ok(server.list_tools()),
    None => Ok(vec![]),
  }
}

#[tauri::command]
pub fn start_mcp_server(
  state: State<'_, AppState>,
) -> Result<String, String> {
  let mut mcp = state.mcp.lock().map_err(|e| e.to_string())?;
  if mcp.is_some() {
    return Ok("MCP server already running".to_string());
  }
  let db = state.db.clone();
  let server = McpServer::new(db);
  server.start().map_err(|e| e.to_string())?;
  *mcp = Some(server);
  Ok("MCP server started".to_string())
}

#[tauri::command]
pub fn stop_mcp_server(
  state: State<'_, AppState>,
) -> Result<String, String> {
  let mut mcp = state.mcp.lock().map_err(|e| e.to_string())?;
  if let Some(mut server) = mcp.take() {
    server.stop().map_err(|e| e.to_string())?;
    Ok("MCP server stopped".to_string())
  } else {
    Ok("MCP server was not running".to_string())
  }
}

#[tauri::command]
pub fn get_stats(state: State<'_, AppState>) -> Result<(i64, i64), String> {
  let db = state.db.lock().map_err(|e| e.to_string())?;
  db.stats().map_err(|e| e.to_string())
}