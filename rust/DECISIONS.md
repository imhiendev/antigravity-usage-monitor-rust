# Architecture Decisions

## ADR-001: Keep Webview UI in JS/CSS, Port Backend & CLI to Pure Rust
Status: accepted (2026-11-28)
Context: `sidecars/panel/src/` and `sidecars/panel/app.js` (~95k LOC) run inside Antigravity's Chromium/Electron webview, whereas `mcp-entry.mjs`, `bridge-daemon.mjs`, `cli-statusline.mjs`, `standalone.mjs`, `trajectory-metrics.mjs`, and `sidecars/panel/backend/` (~57k LOC) run in Node.js and drive CPU/RAM overhead.
Decision: Keep `sidecars/panel/app.js`, `sidecars/panel/styles.css`, and `sidecars/panel/src/` as `keep` static assets served to the webview, and port all Node.js runtime entry points and backend logic to a standalone Rust binary (`tokio` + `axum`).
Consequences: Eliminates the persistent Node.js runtime for MCP/daemon/HTTP/CLI while preserving 100% UI compatibility.

## ADR-002: Thin Adapter for `sidecar_sdk` in `main.mjs`
Status: accepted (2026-11-28)
Context: `sidecars/panel/main.mjs` imports host-provided `sidecar_sdk` when launched as a UI Sidecar, while the default IDE/Desktop flow uses `mcp_config.json` -> `mcp-entry.mjs` -> `bridge-daemon.mjs`.
Decision: Port the primary MCP/daemon/CLI/standalone flow to pure Rust, and keep `main.mjs` as a thin JS adapter delegating backend/API work to the Rust binary when `sidecar_sdk` is used.
Consequences: Full compatibility with both MCP-based and Sidecar-based host modes without reverse-engineering private `sidecar_sdk` internals unnecessarily.

## ADR-003: Skip Build & Packaging Scripts
Status: accepted (2026-11-28)
Context: `host-i18n/scripts/` and `sidecars/panel/scripts/` are build-time/packaging utilities, not runtime components.
Decision: Exclude build/i18n/packaging scripts from the Rust port.
Consequences: Focuses port effort strictly on runtime performance and memory usage.

## ADR-004: Full Compatibility Bar & Incremental Wave Porting
Status: accepted (2026-11-28)
Context: Existing users and Antigravity host integrations rely on exact HTTP API routes, `.deep_stats_cache.json`, SQLite/WAL reading, OAuth/keyring formats, and MCP stdio JSON-RPC 2.0 behavior.
Decision: Preserve all on-disk formats, environment variables, CLI flags, and HTTP API contracts. Port wave-by-wave using `rust-anything` (`bridge`, `record`, `build`, `diff`, `gate`) and verify before installing to `C:\Users\ADMIN\.gemini\config\plugins\`.
Consequences: Safe incremental cutover with zero breaking changes to existing data or host integration.

## ADR-005: Wave Checkpoints
Status: accepted (2026-11-28)
Context: The backend is ~57k LOC across multiple subsystems (MCP, daemon, statusline, standalone server, SQLite/scanner, CloudCode proxy, OAuth/keyring).
Decision: Pause and report progress after each major wave (or immediately on blockers) before proceeding to the next wave or final plugin installation.
Consequences: Predictable milestones and clear verification at each stage.
