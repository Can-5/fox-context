# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/), and the project follows
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Initial project scaffolding (Tauri 2 + Rust core + vanilla JS frontend)
- MCP server: local filesystem, terminal history, notifications access for AI agents
- Local context engine: SQLite storage + Ollama embedding + natural language search
- Zero telemetry: no cloud, no account, no tracking
- Desktop GUI: 4 screens (MCP servers, context search, settings, status)
- CLI: `fox-context` command-line interface
- Packaging: .rpm (Fedora primary), .deb, .AppImage

## [0.1.0] - 2026-12-20

### Added

- First public release: Linux desktop MCP bridge & context memory
- MCP protocol server exposing local desktop resources to AI agents
- SQLite-based context history with Ollama-powered semantic search
- Tauri 2 desktop app with Vanilla JS + Tailwind CSS frontend
- System integration: inotify file watching, D-Bus notifications, Polkit/PKExec
- Release assets: Linux x64 and ARM64 binaries, checksums

[Unreleased]: https://github.com/Can-5/fox-context/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Can-5/fox-context/releases/tag/v0.1.0