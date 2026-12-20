#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;
use tauri::Manager;
use tokio::sync::Mutex;

mod commands;
mod db;
mod mcp;
mod ollama;
mod tray;

use db::ContextDb;
use mcp::McpServer;

struct AppState {
  db: Arc<Mutex<ContextDb>>,
  mcp: Arc<Mutex<Option<McpServer>>>,
}

fn main() {
  tauri::Builder::default()
    .plugin(tauri_plugin_log::Builder::new().build())
    .manage(AppState {
      db: Arc::new(Mutex::new(ContextDb::new().expect("failed to open context db"))),
      mcp: Arc::new(Mutex::new(None)),
    })
    .invoke_handler(tauri::generate_handler![
      commands::health_check,
      commands::get_settings,
      commands::save_settings,
      commands::search_context,
      commands::get_context_history,
      commands::list_mcp_servers,
      commands::start_mcp_server,
      commands::stop_mcp_server,
      commands::get_stats,
    ])
    .setup(|app| {
      let app_handle = app.handle().clone();
      tray::create_tray(&app_handle)?;
      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while running FoxContext application");
}