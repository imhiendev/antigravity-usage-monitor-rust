//! Pure Rust MCP host, daemon supervisor, and CLI front-door for Antigravity Usage Monitor.

mod win_proc;

use mcp_entry_rs::port::{
    handle_mcp_json_rpc_message, is_one_shot_cli_parent_command, read_mcp_server_version,
};
use serde_json::Value;
use std::env;
use std::io::{self, BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
enum FramingMode {
    Line,
    Lsp,
}

fn find_plugin_root() -> PathBuf {
    if let Ok(explicit) = env::var("USAGE_MONITOR_PLUGIN_ROOT") {
        let p = PathBuf::from(explicit.trim());
        if p.join("sidecars/panel/bridge-daemon.mjs").exists() {
            return p;
        }
    }
    if let Ok(exe) = env::current_exe()
        && let Some(dir) = exe.parent()
    {
        for ancestor in [
            dir,
            dir.parent().unwrap_or(dir),
            dir.parent().and_then(|p| p.parent()).unwrap_or(dir),
        ] {
            if ancestor.join("sidecars/panel/bridge-daemon.mjs").exists() {
                return ancestor.to_path_buf();
            }
        }
    }
    if let Ok(cwd) = env::current_dir()
        && cwd.join("sidecars/panel/bridge-daemon.mjs").exists()
    {
        return cwd;
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn read_server_version_from_root(root: &Path) -> String {
    let manifest = root.join("plugin.json");
    if let Ok(raw) = std::fs::read_to_string(&manifest)
        && let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&raw)
        && let Some(Value::String(ver)) = map.get("version")
    {
        let trimmed = ver.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    match read_mcp_server_version() {
        Ok(Value::String(s)) if !s.trim().is_empty() => s,
        _ => "1.5.6".to_string(),
    }
}

fn write_json_rpc_response(
    out: &mut impl Write,
    payload: &Value,
    mode: FramingMode,
) -> io::Result<()> {
    let serialized = serde_json::to_string(payload).map_err(io::Error::other)?;
    match mode {
        FramingMode::Lsp => {
            write!(
                out,
                "Content-Length: {}\r\n\r\n{}",
                serialized.len(),
                serialized
            )?;
        }
        FramingMode::Line => {
            writeln!(out, "{serialized}")?;
        }
    }
    out.flush()
}

fn dispatch_parsed_payload(
    out: &mut impl Write,
    parsed: Value,
    server_version: &str,
    mode: FramingMode,
) -> io::Result<()> {
    match parsed {
        Value::Array(items) => {
            let mut batch_out = Vec::new();
            for item in items {
                if let Ok(resp) =
                    handle_mcp_json_rpc_message(item, Some(server_version.to_string()))
                    && !resp.is_null()
                {
                    batch_out.push(resp);
                }
            }
            if !batch_out.is_empty() {
                write_json_rpc_response(out, &Value::Array(batch_out), mode)?;
            }
        }
        other => {
            if let Ok(resp) = handle_mcp_json_rpc_message(other, Some(server_version.to_string()))
                && !resp.is_null()
            {
                write_json_rpc_response(out, &resp, mode)?;
            }
        }
    }
    Ok(())
}

fn current_parent_is_oneshot_cli() -> bool {
    win_proc::read_ancestor_command_lines(std::process::id())
        .into_iter()
        .any(|cmd| {
            matches!(
                is_one_shot_cli_parent_command(Value::String(cmd)),
                Ok(Value::Bool(true))
            )
        })
}

fn spawn_bridge_daemon(plugin_root: &Path) -> io::Result<Child> {
    let panel_dir = plugin_root.join("sidecars/panel");
    let daemon_script = panel_dir.join("bridge-daemon.mjs");
    let mut cmd = Command::new("node");
    cmd.arg(&daemon_script)
        .current_dir(&panel_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .env(
            "USAGE_MONITOR_HOST_PPID",
            format!("0,{}", std::process::id()),
        );
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn()
}

struct ShutdownSignal {
    flag: AtomicBool,
    lock: Mutex<bool>,
    cv: Condvar,
}

impl ShutdownSignal {
    fn new() -> Self {
        Self {
            flag: AtomicBool::new(false),
            lock: Mutex::new(false),
            cv: Condvar::new(),
        }
    }

    fn is_set(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }

    fn trigger(&self) {
        self.flag.store(true, Ordering::SeqCst);
        if let Ok(mut guard) = self.lock.lock() {
            *guard = true;
            self.cv.notify_all();
        }
    }

    fn wait_timeout(&self, dur: Duration) {
        if let Ok(guard) = self.lock.lock()
            && !*guard
        {
            let _ = self.cv.wait_timeout(guard, dur);
        }
    }
}

fn run_daemon_supervisor(plugin_root: PathBuf, shutdown: Arc<ShutdownSignal>) {
    if current_parent_is_oneshot_cli() || shutdown.is_set() {
        return;
    }

    let mut rapid_crash_count: u32 = 0;
    while !shutdown.is_set() {
        let started = Instant::now();
        let mut child = match spawn_bridge_daemon(&plugin_root) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("[usage-monitor-host] failed to spawn bridge-daemon: {e}");
                shutdown.wait_timeout(Duration::from_secs(2));
                continue;
            }
        };

        if let Some(stderr) = child.stderr.take() {
            thread::spawn(move || {
                let mut reader = io::BufReader::new(stderr);
                let mut line = String::new();
                while let Ok(n) = reader.read_line(&mut line) {
                    if n == 0 {
                        break;
                    }
                    let _ = io::stderr().write_all(line.as_bytes());
                    line.clear();
                }
            });
        }

        let mut child_stdin = child.stdin.take();
        let child_slot = Arc::new(Mutex::new(Some(child)));
        let child_wait_slot = Arc::clone(&child_slot);
        let (exit_tx, exit_rx) = std::sync::mpsc::channel::<i32>();
        let notify_shutdown = Arc::clone(&shutdown);

        // Block on `wait()` in a helper thread instead of polling `try_wait()` every 80ms.
        thread::spawn(move || {
            let code = loop {
                if notify_shutdown.is_set() {
                    break 0;
                }
                let status = {
                    let mut guard = match child_wait_slot.lock() {
                        Ok(g) => g,
                        Err(_) => break 1,
                    };
                    match guard.as_mut() {
                        Some(c) => c.try_wait(),
                        None => break 0,
                    }
                };
                match status {
                    Ok(Some(s)) => break s.code().unwrap_or(1),
                    Ok(None) => notify_shutdown.wait_timeout(Duration::from_millis(500)),
                    Err(_) => break 1,
                }
            };
            let _ = exit_tx.send(code);
        });

        let exit_code = exit_rx.recv().unwrap_or(1);
        if shutdown.is_set() {
            if let Some(mut stdin) = child_stdin.take() {
                let _ = stdin.write_all(b"SHUTDOWN_DISPOSE\n");
                let _ = stdin.flush();
            }
            if let Ok(mut guard) = child_slot.lock()
                && let Some(mut c) = guard.take()
            {
                let deadline = Instant::now() + Duration::from_millis(1800);
                while Instant::now() < deadline {
                    if let Ok(Some(_)) = c.try_wait() {
                        return;
                    }
                    thread::sleep(Duration::from_millis(40));
                }
                let _ = c.kill();
                let _ = c.wait();
            }
            return;
        }

        let ran_ms = started.elapsed().as_millis();
        let delay_ms = if exit_code == 0 {
            rapid_crash_count = 0;
            120
        } else if ran_ms < 10_000 {
            rapid_crash_count = rapid_crash_count.saturating_add(1);
            let exp = (rapid_crash_count - 1).min(5);
            (1000_u64 << exp).min(30_000)
        } else {
            rapid_crash_count = 0;
            350
        };

        shutdown.wait_timeout(Duration::from_millis(delay_ms));
    }
}

fn process_mcp_stream<R: Read, W: Write>(
    mut reader: R,
    mut writer: W,
    server_version: &str,
) -> io::Result<()> {
    let mut mode = FramingMode::Line;
    let mut raw_buf: Vec<u8> = Vec::new();
    let mut chunk = [0_u8; 8192];

    loop {
        let n = reader.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        raw_buf.extend_from_slice(&chunk[..n]);

        while !raw_buf.is_empty() {
            let preview_len = raw_buf.len().min(64);
            let preview = String::from_utf8_lossy(&raw_buf[..preview_len]);
            let trimmed_start = preview.trim_start();
            if trimmed_start
                .get(..15)
                .is_some_and(|p| p.eq_ignore_ascii_case("Content-Length:"))
            {
                mode = FramingMode::Lsp;
                let sep = raw_buf
                    .windows(4)
                    .position(|w| w == b"\r\n\r\n")
                    .map(|idx| (idx, 4))
                    .or_else(|| {
                        raw_buf
                            .windows(2)
                            .position(|w| w == b"\n\n")
                            .map(|idx| (idx, 2))
                    });
                let Some((header_end, sep_len)) = sep else {
                    break;
                };
                let header_str = String::from_utf8_lossy(&raw_buf[..header_end]);
                let content_len = header_str.lines().find_map(|line| {
                    let lower = line.to_ascii_lowercase();
                    lower
                        .strip_prefix("content-length:")
                        .and_then(|rest| rest.trim().parse::<usize>().ok())
                });
                let Some(content_len) = content_len else {
                    raw_buf.drain(..header_end + sep_len);
                    continue;
                };
                let total_frame_len = header_end + sep_len + content_len;
                if raw_buf.len() < total_frame_len {
                    break;
                }
                let body_str =
                    String::from_utf8_lossy(&raw_buf[header_end + sep_len..total_frame_len])
                        .to_string();
                raw_buf.drain(..total_frame_len);
                if let Ok(parsed) = serde_json::from_str::<Value>(&body_str) {
                    dispatch_parsed_payload(&mut writer, parsed, server_version, FramingMode::Lsp)?;
                }
                continue;
            }

            let Some(nl_idx) = raw_buf.iter().position(|&b| b == b'\n') else {
                break;
            };
            let line_str = String::from_utf8_lossy(&raw_buf[..nl_idx])
                .trim()
                .to_string();
            raw_buf.drain(..=nl_idx);
            if line_str.is_empty() {
                continue;
            }
            if let Ok(parsed) = serde_json::from_str::<Value>(&line_str) {
                dispatch_parsed_payload(&mut writer, parsed, server_version, mode)?;
            }
        }
    }
    Ok(())
}

fn forward_node_script(plugin_root: &Path, rel_script: &str, args: &[String]) -> i32 {
    let script_path = plugin_root.join(rel_script);
    let status = Command::new("node").arg(script_path).args(args).status();
    match status {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("[usage-monitor-host] failed to run {rel_script}: {e}");
            1
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let plugin_root = find_plugin_root();
    let server_version = read_server_version_from_root(&plugin_root);

    if let Some(first) = args.first().map(String::as_str) {
        match first {
            "--version" | "-V" => {
                println!("usage-monitor-host {server_version}");
                return;
            }
            "--help" | "-h" => {
                println!(
                    "usage-monitor-host {server_version}\n\
                     Usage:\n  \
                       usage-monitor-host [mcp]            Run zero-tool MCP stdio host & daemon supervisor\n  \
                       usage-monitor-host statusline ...   Run CLI statusLine\n  \
                       usage-monitor-host standalone ...   Run standalone Web UI server"
                );
                return;
            }
            "statusline" => {
                std::process::exit(forward_node_script(
                    &plugin_root,
                    "sidecars/panel/cli-statusline.mjs",
                    &args[1..],
                ));
            }
            "standalone" => {
                std::process::exit(forward_node_script(
                    &plugin_root,
                    "sidecars/panel/standalone.mjs",
                    &args[1..],
                ));
            }
            "mcp" => {}
            _ => {}
        }
    }

    let shutting_down = Arc::new(ShutdownSignal::new());
    let supervisor_flag = Arc::clone(&shutting_down);
    let supervisor_root = plugin_root.clone();
    let supervisor_handle = thread::spawn(move || {
        run_daemon_supervisor(supervisor_root, supervisor_flag);
    });

    let stdin = io::stdin();
    let stdout = io::stdout();
    let _ = process_mcp_stream(stdin.lock(), stdout.lock(), &server_version);

    shutting_down.trigger();
    let _ = supervisor_handle.join();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_line_framing_initialize_and_tools_list() {
        let input = concat!(
            "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-11-25\"}}\n",
            "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}\n"
        );
        let mut out = Vec::new();
        process_mcp_stream(Cursor::new(input.as_bytes()), &mut out, "1.5.6").unwrap();
        let text = String::from_utf8(out).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2);
        let r1: Value = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(r1["result"]["serverInfo"]["name"], "usage-monitor-host");
        assert_eq!(r1["result"]["serverInfo"]["version"], "1.5.6");
        let r2: Value = serde_json::from_str(lines[1]).unwrap();
        assert_eq!(r2["result"]["tools"], serde_json::json!([]));
    }

    #[test]
    fn test_lsp_framing_ping() {
        let body = "{\"jsonrpc\":\"2.0\",\"id\":9,\"method\":\"ping\"}";
        let frame = format!("Content-Length: {}\r\n\r\n{}", body.len(), body);
        let mut out = Vec::new();
        process_mcp_stream(Cursor::new(frame.as_bytes()), &mut out, "1.5.6").unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with("Content-Length: "));
        assert!(text.contains("\"id\":9"));
    }
}
