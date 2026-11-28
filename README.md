<div align="center">

<img src="assets/logo.svg" alt="Antigravity Usage & Speed Monitor Logo" width="76" />

# Antigravity Usage Monitor (Rust Host + Vietnamese)

Lightweight fork of [**yuhuan-dev/antigravity-usage-monitor**](https://github.com/yuhuan-dev/antigravity-usage-monitor) featuring a **pure Rust MCP host/supervisor** and **full Vietnamese (`vi-VN`) localization** for Google Antigravity 2.0, Antigravity IDE, and Antigravity CLI.

[![Release](https://img.shields.io/github/v/release/imhiendev/antigravity-usage-monitor-rust?style=flat-square&color=2A5E76)](https://github.com/imhiendev/antigravity-usage-monitor-rust/releases/latest)
[![License: GPLv3](https://img.shields.io/badge/license-GPLv3-blue?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.100%2B-orange?style=flat-square)](rust/app/Cargo.toml)
[![Platform](https://img.shields.io/badge/platform-Windows%20x64-6366f1?style=flat-square)](#quick-install-no-build-required)

</div>

---

## Quick Install (No Build Required)

### Option 1: Download Prebuilt Release (Fastest)

1. Download `antigravity-usage-monitor-rust-v1.5.6-win-x64.zip` from [**Latest Release**](https://github.com/imhiendev/antigravity-usage-monitor-rust/releases/latest).
2. Extract it straight into your Antigravity plugins folder:
   ```text
   %USERPROFILE%\.gemini\config\plugins\antigravity-usage-monitor
   ```
   *(Make sure `plugin.json`, `mcp_config.json`, and `bin\usage-monitor-host.exe` are directly inside that folder.)*
3. **Restart Antigravity**.

### Option 2: Git Clone → Export Straight to `.gemini`

```powershell
git clone https://github.com/imhiendev/antigravity-usage-monitor-rust.git
cd antigravity-usage-monitor-rust
.\install.ps1
```

`install.ps1` copies the prebuilt Rust binary (`bin\usage-monitor-host.exe`) and plugin files directly into `%USERPROFILE%\.gemini\config\plugins\antigravity-usage-monitor` and configures `mcp_config.json` automatically. **Restart Antigravity** and it works immediately — no Rust or Node build step needed.

To switch the UI to Vietnamese: open **Controls → General → Language → Tiếng Việt** (or **Follow System**).

---

## What's New in This Fork

- **Pure Rust MCP Host & Supervisor ([`rust/app`](rust/app/src/main.rs), [`rust/mcp-entry-rs`](rust/mcp-entry-rs/src/port.rs)):**
  - Replaces the persistent `node mcp-entry.mjs` runtime with a **~2.39 MB** native binary (`usage-monitor-host.exe`).
  - Uses native Win32 APIs (`CreateToolhelp32Snapshot` + `NtQueryInformationProcess` in [`win_proc.rs`](rust/app/src/win_proc.rs)) to inspect parent processes without spawning `powershell.exe`.
  - Uses `Condvar`-based shutdown signaling (0% idle CPU, ~55.1 ms min cold MCP `initialize` + `tools/list` vs ~123.5 ms in Node.js).
  - Core MCP logic verified against the JS reference (`338/338` cases passing).
- **Full Vietnamese (`vi-VN`) Localization:**
  - Complete 1,240-key UI translation ([`vi-VN.js`](sidecars/panel/src/i18n/vi-VN.js)), Vietnamese date/weekday formatters, CLI `statusLine` labels, OAuth login callback, and standalone auth page.

---

## Preview

<p align="center">
  <img src="assets/preview-vi.png" alt="Antigravity Usage Monitor Vietnamese UI" width="760" />
</p>

---

## Build from Source (Optional)

```powershell
# Rust MCP host binary
cargo test --manifest-path rust/app/Cargo.toml
cargo build --release --manifest-path rust/app/Cargo.toml

# Frontend bundle (if editing UI/i18n)
cd sidecars/panel
node scripts/build-bundle.mjs
```

---

## Credits & License

- **Upstream:** Forked from [yuhuan-dev/antigravity-usage-monitor](https://github.com/yuhuan-dev/antigravity-usage-monitor).
- **License:** [GNU General Public License v3.0](LICENSE).
