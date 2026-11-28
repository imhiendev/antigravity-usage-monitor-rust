# Rust Port Map — antigravity-usage-monitor

Goal: Port all Node.js runtime components (MCP host, bridge daemon, CLI statusline, standalone server, trajectory metrics, and backend modules) to a pure Rust binary while keeping Webview UI assets (`app.js`, `styles.css`, `src/`) and `main.mjs` (`sidecar_sdk` thin adapter).

## ADRs
- [DECISIONS.md](DECISIONS.md): ADR-001 through ADR-005

## Out of Scope (`keep` / skipped)
- `sidecars/panel/app.js`, `sidecars/panel/styles.css`, `sidecars/panel/src/**` (Webview UI — `keep`)
- `sidecars/panel/main.mjs` (`sidecar_sdk` thin adapter — `keep` as thin wrapper)
- `host-i18n/scripts/**`, `sidecars/panel/scripts/**` (build/packaging scripts — skipped)

## Waves & Units

### Wave 0 — Entry Points & Front Door (`start_here`)
- [x] `sidecars/panel/mcp-entry.mjs` — `done` (338/338 `gate` passed)
- [x] `rust/app` (`usage-monitor-host.exe`) — `done` (pure Rust MCP stdio host + daemon supervisor + CLI front-door, 2/2 tests + clippy clean)
- [ ] `sidecars/panel/cli-statusline.mjs` — `in_progress` (ANSI 24-bit CLI statusLine; bridged to `rust/cli-statusline-rs`)
- [ ] `sidecars/panel/standalone.mjs` — `in_progress` (Standalone CLI launcher; bridged to `rust/standalone-rs`)
- [ ] `sidecars/panel/bridge-daemon.mjs` — `in_progress` (Window bridge daemon; bridged to `rust/bridge-daemon-rs`)

### Wave 1 — Core Metrics & Shared Protocols
- [ ] `sidecars/panel/shared/` — `open`
- [ ] `sidecars/panel/trajectory-metrics.mjs` — `open`

### Wave 2 — Backend Subsystems (`sidecars/panel/backend/`)
- [ ] `sidecars/panel/backend/` + `sidecars/panel/backend/host-i18n/` — `open` (SQLite reader, local scanner, telemetry builder, window bridge, CloudCode proxy, OAuth/keyring, standalone server, etc.)

### Final — Lift & Plugin Installation
- [ ] `rust/app` lift to pure Rust binary
- [ ] Install into `C:\Users\ADMIN\.gemini\config\plugins\antigravity-usage-monitor` and verify
