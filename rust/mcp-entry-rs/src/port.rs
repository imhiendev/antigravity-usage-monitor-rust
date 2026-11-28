//! The Rust port of `sidecars/panel/mcp-entry.mjs`.

#![forbid(unsafe_code)]

use regex::Regex;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

const SUPPORTED_MCP_VERSIONS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const DEFAULT_MCP_VERSION: &str = "2025-03-26";
const FALLBACK_SERVER_VERSION: &str = "1.4.4";

fn js_is_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else if let Some(f) = n.as_f64() {
                if f == 0.0 {
                    "0".to_string()
                } else {
                    f.to_string()
                }
            } else {
                n.to_string()
            }
        }
        Value::String(s) => s.clone(),
        Value::Array(arr) => arr.iter().map(js_to_string).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

fn js_or_empty_string(v: Option<&Value>) -> String {
    match v {
        Some(val) if js_is_truthy(val) => js_to_string(val),
        _ => String::new(),
    }
}

fn find_plugin_manifest() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("plugin.json"));
        candidates.push(dir.join("../../plugin.json"));
    }
    candidates.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugin.json"));
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("plugin.json"));
    }
    candidates.into_iter().find(|p| p.exists())
}

/// Port of `readMcpServerVersion` (`sidecars/panel/mcp-entry.mjs:30`).
pub fn read_mcp_server_version() -> Result<Value, String> {
    if let Some(manifest_path) = find_plugin_manifest()
        && let Ok(raw) = fs::read_to_string(&manifest_path)
        && let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&raw)
        && let Some(Value::String(ver)) = map.get("version")
    {
        let trimmed = ver.trim();
        if !trimmed.is_empty() {
            return Ok(Value::String(trimmed.to_string()));
        }
    }
    Ok(Value::String(FALLBACK_SERVER_VERSION.to_string()))
}

/// Port of `handleMcpJsonRpcMessage` (`sidecars/panel/mcp-entry.mjs:51`).
pub fn handle_mcp_json_rpc_message(
    msg: Value,
    server_version: Option<String>,
) -> Result<Value, String> {
    let map = match msg {
        Value::Object(m) => m,
        _ => return Ok(Value::Null),
    };

    let Some(id) = map.get("id").cloned() else {
        return Ok(Value::Null);
    };

    let version = server_version.unwrap_or_else(|| FALLBACK_SERVER_VERSION.to_string());
    let method = js_or_empty_string(map.get("method"));

    if method == "initialize" {
        let requested_raw = map
            .get("params")
            .and_then(|p| p.as_object())
            .and_then(|p| p.get("protocolVersion"));
        let requested = js_or_empty_string(requested_raw).trim().to_string();
        let protocol_version = if SUPPORTED_MCP_VERSIONS.contains(&requested.as_str()) {
            requested
        } else {
            DEFAULT_MCP_VERSION.to_string()
        };
        return Ok(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": protocol_version,
                "capabilities": {
                    "tools": {}
                },
                "serverInfo": {
                    "name": "usage-monitor-host",
                    "version": version
                }
            }
        }));
    }

    if method == "ping" {
        return Ok(json!({ "jsonrpc": "2.0", "id": id, "result": {} }));
    }
    if method == "tools/list" {
        return Ok(json!({ "jsonrpc": "2.0", "id": id, "result": { "tools": [] } }));
    }
    if method == "resources/list" {
        return Ok(json!({ "jsonrpc": "2.0", "id": id, "result": { "resources": [] } }));
    }
    if method == "resources/templates/list" {
        return Ok(json!({ "jsonrpc": "2.0", "id": id, "result": { "resourceTemplates": [] } }));
    }
    if method == "prompts/list" {
        return Ok(json!({ "jsonrpc": "2.0", "id": id, "result": { "prompts": [] } }));
    }

    Ok(json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": -32601,
            "message": format!("Method not found: {method}")
        }
    }))
}

fn cli_regexes() -> &'static (Regex, Regex, Regex) {
    static RE: OnceLock<(Regex, Regex, Regex)> = OnceLock::new();
    RE.get_or_init(|| {
        // INFALLIBLE: static regex literals validated at compile/test time
        let is_agy =
            Regex::new(r#"(?i)(?:^|[\s/\\"'])(?:agy|antigravity-cli)(?:\.exe)?(?:["'\s]|$)"#)
                .expect("valid agy regex");
        // INFALLIBLE: static regex literal
        let is_hub =
            Regex::new(r"(?i)(?:^|\s)(?:--hub\b|remote-control\b)").expect("valid hub regex");
        // INFALLIBLE: static regex literal
        let is_oneshot =
            Regex::new(r"(?:^|\s)(?:-p\b|--print\b|--print-timeout\b|--output-format\b)")
                .expect("valid oneshot regex");
        (is_agy, is_hub, is_oneshot)
    })
}

pub(crate) fn is_one_shot_cli_parent_command_str(cmd_line: &str) -> bool {
    let cmd = cmd_line.trim();
    if cmd.is_empty() {
        return false;
    }
    let (is_agy, is_hub, is_oneshot) = cli_regexes();
    is_agy.is_match(cmd) && !is_hub.is_match(cmd) && is_oneshot.is_match(cmd)
}

/// Port of `isOneShotCliParentCommand` (`sidecars/panel/mcp-entry.mjs:119`).
pub fn is_one_shot_cli_parent_command(cmd_line: Value) -> Result<Value, String> {
    let cmd = if js_is_truthy(&cmd_line) {
        js_to_string(&cmd_line)
    } else {
        String::new()
    };
    Ok(Value::Bool(is_one_shot_cli_parent_command_str(&cmd)))
}

fn parse_js_integer(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Some(i)
            } else if let Some(f) = n.as_f64()
                && f.is_finite()
                && f.fract() == 0.0
                && f >= i64::MIN as f64
                && f <= i64::MAX as f64
            {
                Some(f as i64)
            } else {
                None
            }
        }
        Value::String(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                Some(0)
            } else {
                trimmed.parse::<f64>().ok().and_then(|f| {
                    if f.is_finite()
                        && f.fract() == 0.0
                        && f >= i64::MIN as f64
                        && f <= i64::MAX as f64
                    {
                        Some(f as i64)
                    } else {
                        None
                    }
                })
            }
        }
        Value::Bool(b) => Some(i64::from(*b)),
        Value::Null => Some(0),
        _ => None,
    }
}

fn is_shell_wrapper_command(cmd_line: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        // INFALLIBLE: static regex literal
        Regex::new(
            r#"(?i)(?:^|[\s/\\"'])(?:cmd|powershell|pwsh|sh|bash|zsh|dash|env|node)(?:\.exe)?(?:["'\s]|$)"#,
        )
        .expect("valid shell wrapper regex")
    });
    re.is_match(cmd_line)
}

fn parse_linux_proc_parent_pid(stat_text: &str) -> i64 {
    let Some(rp) = stat_text.rfind(')') else {
        return 0;
    };
    let rest = stat_text[rp + 1..].trim();
    let mut parts = rest.split_whitespace();
    let _state = parts.next();
    let Some(ppid_str) = parts.next() else {
        return 0;
    };
    match ppid_str.parse::<i64>() {
        Ok(p) if p > 1 => p,
        _ => 0,
    }
}

fn read_ancestor_command_lines(ppid: i64, platform: &str) -> Vec<String> {
    if ppid <= 1 {
        return Vec::new();
    }
    if platform == "linux" && Path::new("/proc").exists() {
        let mut cmds = Vec::new();
        let parent_cmd_path = format!("/proc/{ppid}/cmdline");
        let mut parent_cmd = String::new();
        if let Ok(bytes) = fs::read(&parent_cmd_path) {
            parent_cmd = String::from_utf8_lossy(&bytes)
                .replace('\0', " ")
                .trim()
                .to_string();
            if !parent_cmd.is_empty() {
                cmds.push(parent_cmd.clone());
            }
        }
        if !is_one_shot_cli_parent_command_str(&parent_cmd)
            && (parent_cmd.is_empty() || is_shell_wrapper_command(&parent_cmd))
        {
            let stat_path = format!("/proc/{ppid}/stat");
            if let Ok(stat_text) = fs::read_to_string(&stat_path) {
                let grand_pid = parse_linux_proc_parent_pid(&stat_text);
                if grand_pid > 1 {
                    let grand_cmd_path = format!("/proc/{grand_pid}/cmdline");
                    if let Ok(bytes) = fs::read(&grand_cmd_path) {
                        let grand_cmd = String::from_utf8_lossy(&bytes)
                            .replace('\0', " ")
                            .trim()
                            .to_string();
                        if !grand_cmd.is_empty() {
                            cmds.push(grand_cmd);
                        }
                    }
                }
            }
        }
        return cmds;
    }

    if platform == "win32" {
        let ps_script = format!(
            "$p = Get-CimInstance Win32_Process -Filter 'ProcessId={ppid}'; \
             if ($p) {{ $out = @(); if ($p.CommandLine) {{ $out += [string]$p.CommandLine }}; \
             if ($p.ParentProcessId -gt 1) {{ $g = Get-CimInstance Win32_Process -Filter ('ProcessId=' + $p.ParentProcessId); \
             if ($g -and $g.CommandLine) {{ $out += [string]$g.CommandLine }} }}; \
             if ($out.Count -gt 0) {{ $out | ConvertTo-Json -Compress }} }}"
        );
        let mut cmd = Command::new("powershell.exe");
        cmd.args(["-NoProfile", "-NonInteractive", "-Command", &ps_script]);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        if let Ok(output) = cmd.output()
            && output.status.success()
        {
            let raw = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !raw.is_empty()
                && let Ok(parsed) = serde_json::from_str::<Value>(&raw)
            {
                let items = match parsed {
                    Value::Array(arr) => arr,
                    other => vec![other],
                };
                return items
                    .into_iter()
                    .map(|v| js_to_string(&v).trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
            }
        }
        return Vec::new();
    }

    Vec::new()
}

/// Port of `shouldSkipDaemonForParentProcess` (`sidecars/panel/mcp-entry.mjs:263`).
pub async fn should_skip_daemon_for_parent_process(
    ppid: Option<Value>,
    options: Value,
) -> Result<Value, String> {
    if options.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'platform')".to_string());
    }

    let pid = match ppid {
        Some(v) => match parse_js_integer(&v) {
            Some(p) if p > 1 => p,
            _ => return Ok(Value::Bool(false)),
        },
        None => return Ok(Value::Bool(false)),
    };

    let platform = if crate::js::is_undefined(&options) {
        None
    } else {
        options
            .as_object()
            .and_then(|o| o.get("platform"))
            .and_then(|p| p.as_str())
    }
    .unwrap_or(if cfg!(windows) {
        "win32"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        "darwin"
    })
    .to_string();

    let cmds = read_ancestor_command_lines(pid, &platform);
    let skip = cmds
        .iter()
        .any(|cmd| is_one_shot_cli_parent_command_str(cmd));
    Ok(Value::Bool(skip))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handle_initialize_and_methods() {
        let init = handle_mcp_json_rpc_message(
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-11-25"}}),
            Some("1.5.6".to_string()),
        )
        .unwrap();
        assert_eq!(init["result"]["protocolVersion"], "2025-11-25");
        assert_eq!(init["result"]["serverInfo"]["version"], "1.5.6");

        let tools = handle_mcp_json_rpc_message(
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
            None,
        )
        .unwrap();
        assert_eq!(tools["result"]["tools"], json!([]));
    }

    #[test]
    fn test_oneshot_cli_detection() {
        assert!(is_one_shot_cli_parent_command_str(
            "agy -p \"hello\" --output-format json"
        ));
        assert!(!is_one_shot_cli_parent_command_str("agy --hub"));
        assert!(!is_one_shot_cli_parent_command_str("node script.mjs -p"));
    }
}
