<div align="center">

<img src="assets/logo.svg" alt="Antigravity Usage & Speed Monitor Logo" width="76" />

# Antigravity Usage Monitor (Rust Host + Vietnamese)

Lightweight fork of [**yuhuan-dev/antigravity-usage-monitor**](https://github.com/yuhuan-dev/antigravity-usage-monitor) featuring a **pure Rust MCP host/supervisor** and **full Vietnamese (`vi-VN`) localization** for Google Antigravity 2.0, Antigravity IDE, and Antigravity CLI.

[![License: GPLv3](https://img.shields.io/badge/license-GPLv3-blue?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.100%2B-orange?style=flat-square)](rust/app/Cargo.toml)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-6366f1?style=flat-square)](#build--install)

</div>

---

## What's New in This Fork

- **Pure Rust MCP Host & Supervisor ([`rust/app`](rust/app/src/main.rs), [`rust/mcp-entry-rs`](rust/mcp-entry-rs/src/port.rs)):**
  - Replaces the persistent `node mcp-entry.mjs` runtime with a **~2.39 MB** native binary (`usage-monitor-host.exe`).
  - Uses native Win32 APIs (`CreateToolhelp32Snapshot` + `NtQueryInformationProcess` in [`win_proc.rs`](rust/app/src/win_proc.rs)) to inspect parent processes without spawning `powershell.exe`.
  - Uses `Condvar`-based shutdown signaling (0% idle CPU, ~55.1 ms min cold MCP `initialize` + `tools/list` vs ~123.5 ms in Node.js).
  - Core MCP logic verified against the JS reference (`338/338` cases passing).
- **Full Vietnamese (`vi-VN`) Localization:**
  - Complete 1,240-key UI translation ([`vi-VN.js`](sidecars/panel/src/i18n/vi-VN.js)), Vietnamese date/weekday formatters, CLI `statusLine` labels, OAuth login callback, and standalone auth page.
  - Selectable directly in **Controls → General → Language → Tiếng Việt** (or **Follow System** on `vi-VN` locales).

---

## Preview

<p align="center">
  <img src="assets/preview-vi.png" alt="Antigravity Usage Monitor Vietnamese UI" width="760" />
</p>

---

## Build & Install

### 1. Build the Rust Host Binary

```powershell
cargo test --manifest-path rust/app/Cargo.toml
cargo build --release --manifest-path rust/app/Cargo.toml
```

Output binary: `rust/app/target/release/usage-monitor-host.exe`

### 2. Rebuild Frontend Bundle (Optional, if editing UI/i18n)

```powershell
cd sidecars/panel
node scripts/build-bundle.mjs
```

### 3. Install as an Antigravity Plugin

Copy the plugin files (along with `bin/usage-monitor-host.exe`) into your Antigravity plugins directory (e.g. `~/.gemini/config/plugins/antigravity-usage-monitor`) and set `mcp_config.json` to launch the Rust binary directly:

```json
{
  "mcpServers": {
    "host": {
      "command": "${PLUGIN_ROOT}/bin/usage-monitor-host.exe",
      "args": ["mcp"],
      "env": {
        "USAGE_MONITOR_PLUGIN_DATA": "${PLUGIN_DATA}"
      }
    }
  }
}
```

---

## Credits & License

- **Upstream:** Forked from [yuhuan-dev/antigravity-usage-monitor](https://github.com/yuhuan-dev/antigravity-usage-monitor).
- **License:** [GNU General Public License v3.0](LICENSE).
