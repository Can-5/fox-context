use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::db::ContextDb;

pub struct McpServer {
  db: Arc<Mutex<ContextDb>>,
  running: bool,
}

impl McpServer {
  pub fn new(db: Arc<Mutex<ContextDb>>) -> Self {
    Self { db, running: false }
  }

  pub fn start(&mut self) -> Result<(), String> {
    // MCP server initialization: expose filesystem, terminal history, notifications
    // to AI agents via stdio or HTTP transport
    self.running = true;
    Ok(())
  }

  pub fn stop(&mut self) -> Result<(), String> {
    self.running = false;
    Ok(())
  }

  pub fn list_tools(&self) -> Vec<String> {
    vec![
      "fox_context.read_file".to_string(),
      "fox_context.list_directory".to_string(),
      "fox_context.search_context".to_string(),
      "fox_context.get_notifications".to_string(),
      "fox_context.get_open_windows".to_string(),
    ]
  }

  pub fn is_running(&self) -> bool {
    self.running
  }
}