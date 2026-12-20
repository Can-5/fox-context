# FoxContext

**Local-first MCP bridge & context memory for Linux desktop AI agents.** Give Claude Code, OpenCode, Codex, and Gemini CLI access to your local desktop resources — filesystem, terminal history, notifications, open windows — through the Model Context Protocol. Zero telemetry. No account. No cloud.

![FoxContext hero screenshot](docs/images/hero.svg)

---

## Who it's for

Linux desktop users who run AI coding agents (Claude Code, OpenCode, Codex, Gemini CLI) and want them to access local project files, command history, and desktop context without sending data to the cloud.

- **Developers** using AI agents on Fedora/KDE (or any Linux desktop)
- **Privacy-conscious teams** that can't send code/context to external APIs
- **Ollama users** who want local embeddings + semantic search over their work history

---

## What it does

| Feature | Description |
|---------|-------------|
| **MCP server** | Exposes local filesystem, terminal history, notifications, and open windows to AI agents via stdio |
| **Context engine** | SQLite storage of file/activity history with Ollama-powered semantic search |
| **Zero telemetry** | Nothing leaves your machine. No account, no cloud, no tracking |
| **Desktop GUI** | 4 screens: MCP servers, context search, history, settings |
| **CLI** | `fox-context` command: start MCP, search context, check status |
| **Local-first** | Ollama embedding model runs entirely on your machine |

---

## Quick start

### Option 1: Pre-built package (Fedora / RPM)

```bash
# Download from GitHub Releases
wget https://github.com/Can-5/fox-context/releases/download/v0.1.0/fox-context-0.1.0-1.x86_64.rpm

# Install
sudo dnf install fox-context-0.1.0-1.x86_64.rpm

# Run
fox-context
```

### Option 2: AppImage (any Linux)

```bash
chmod +x fox-context-0.1.0-x86_64.AppImage
./fox-context-0.1.0-x86_64.AppImage
```

### Option 3: Build from source

```bash
# Requirements: Rust (edition 2021), cargo-tauri v2, webkit2gtk-4.1, gtk3
cargo install tauri-cli --version '^2'

cd src-tauri
cargo tauri build --bundles rpm,deb,appimage
```

Output: `src-tauri/target/release/fox-context` and bundles in `src-tauri/target/release/bundle/`.

---

## Using the MCP server

Start the MCP server from the GUI (click **Start MCP Server**) or via CLI:

```bash
fox-context --mcp
```

Then configure your AI agent to connect. Example for Claude Code:

```json
{
  "mcpServers": {
    "fox-context": {
      "command": "fox-context",
      "args": ["--mcp"]
    }
  }
}
```

Available MCP tools:
- `fox_context.read_file` — read a local file
- `fox_context.list_directory` — list directory contents
- `fox_context.search_context` — semantic search over local context
- `fox_context.get_notifications` — read desktop notifications
- `fox_context.get_open_windows` — list open application windows

---

## Context search

Search your local history with natural language. Powered by Ollama embeddings (runs locally):

```bash
fox-context --search "find notes about the API refactor from last week"
```

Configure your Ollama model in **Settings** → Ollama URL/Model (default: `http://localhost:11434`, model `nomic-embed-text`).

---

## Screenshots

![MCP bridge diagram](docs/images/mcp-bridge.svg)

![Settings screen](docs/images/settings.svg)

---

## Honest limitations

- **Linux only** — Windows/macOS support not planned for v0.1.0
- **Root needed** for some operations (notification access, file watching via inotify) — uses Polkit/PKExec
- **Ollama required** for semantic search; keyword search works without it
- **MCP stdio transport** — HTTP/SSE not yet supported
- **No cloud sync** — data stays on your machine; export is local JSON only

---

## Project structure

```
web/              vanilla JS + HTML + Tailwind CSS frontend (4 screens)
src-tauri/src/    Rust core: MCP server, SQLite DB, Ollama client, tray
src-tauri/tests/  unit + integration tests
docs/             documentation + screenshots
examples/         MCP client configuration examples
```

---

## Changelog & releases

See [CHANGELOG.md](CHANGELOG.md) for version history. Releases are published on [GitHub Releases](https://github.com/Can-5/fox-context/releases) with checksums for verification.

---

## Contributing

Bug reports, feature requests, and pull requests are welcome. See [CONTRIBUTING](CONTRIBUTING.md) (coming soon).

---

## License

[MIT](LICENSE) © 2026 Can-5 (İlkaycan) — https://github.com/Can-5