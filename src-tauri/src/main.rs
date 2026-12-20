use std::env;
use std::process;

mod db;
mod mcp;

use db::ContextDb;

fn main() {
  let args: Vec<String> = env::args().collect();

  if args.len() < 2 {
    eprintln!("Usage: fox-context <command> [args]");
    eprintln!("Commands:");
    eprintln!("  mcp                  Start MCP server (stdio transport)");
    eprintln!("  search <query>       Search local context");
    eprintln!("  history              List recent context entries");
    eprintln!("  status               Show context store statistics");
    process::exit(1);
  }

  match args[1].as_str() {
    "mcp" => {
      let db = ContextDb::new().expect("failed to open context db");
      let mut server = mcp::McpServer::new(std::sync::Arc::new(std::sync::Mutex::new(db)));
      server.start_stdio().expect("MCP server failed");
    }
    "search" => {
      if args.len() < 3 {
        eprintln!("Usage: fox-context search <query>");
        process::exit(1);
      }
      let db = ContextDb::new().expect("failed to open context db");
      let results = db.search_entries(&args[2], 50).expect("search failed");
      for entry in results {
        println!("{} | {} | {}", entry.created_at, entry.title, entry.path.unwrap_or_default());
      }
    }
    "history" => {
      let db = ContextDb::new().expect("failed to open context db");
      let entries = db.list_entries(100).expect("history failed");
      for entry in entries {
        println!("{} | {} | {} | {}", entry.created_at, entry.r#type, entry.title, entry.path.unwrap_or_default());
      }
    }
    "status" => {
      let db = ContextDb::new().expect("failed to open context db");
      let (count, types) = db.stats().expect("stats failed");
      println!("FoxContext status:");
      println!("  Entries: {}", count);
      println!("  Types: {}", types);
    }
    _ => {
      eprintln!("Unknown command: {}", args[1]);
      process::exit(1);
    }
  }
}