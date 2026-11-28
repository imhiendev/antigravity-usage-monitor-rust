//! JS bindings for `sidecars/panel/mcp-entry.mjs`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> napi::Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

#[allow(dead_code)]
async fn run_async<T>(f: impl std::future::Future<Output = Result<T, String>>) -> napi::Result<T> {
    use futures::FutureExt as _;
    match std::panic::AssertUnwindSafe(f).catch_unwind().await {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `readMcpServerVersion`.
#[napi(js_name = "readMcpServerVersion")]
pub fn read_mcp_server_version() -> napi::Result<String> {
    run(move || {
        let out = port::read_mcp_server_version()?;
        crate::js::to_json(&out)
    })
}

/// `handleMcpJsonRpcMessage`.
#[napi(js_name = "handleMcpJsonRpcMessage")]
pub fn handle_mcp_json_rpc_message(
    msg: String,
    server_version: Option<String>,
) -> napi::Result<String> {
    run(move || {
        let msg = crate::js::from_json(&msg)?;
        let out = port::handle_mcp_json_rpc_message(msg, server_version)?;
        crate::js::to_json(&out)
    })
}

/// `isOneShotCliParentCommand`.
#[napi(js_name = "isOneShotCliParentCommand")]
pub fn is_one_shot_cli_parent_command(cmd_line: String) -> napi::Result<String> {
    run(move || {
        let cmd_line = crate::js::from_json(&cmd_line)?;
        let out = port::is_one_shot_cli_parent_command(cmd_line)?;
        crate::js::to_json(&out)
    })
}

/// `shouldSkipDaemonForParentProcess`.
#[napi(js_name = "shouldSkipDaemonForParentProcess")]
pub async fn should_skip_daemon_for_parent_process(
    ppid: String,
    options: String,
) -> napi::Result<String> {
    run_async(async move {
        let ppid = crate::js::from_json(&ppid)?;
        let options = crate::js::from_json(&options)?;
        let out = port::should_skip_daemon_for_parent_process(ppid, options).await?;
        crate::js::to_json(&out)
    })
    .await
}

// ---- the binary wire ------------------------------------------------------------------------

thread_local! {
    static WIRE: std::cell::RefCell<Option<(napi::bindgen_prelude::Uint8Array, napi::bindgen_prelude::Uint8Array)>> =
        const { std::cell::RefCell::new(None) };
    static PENDING: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Registers the argument and result buffers `index.cjs` writes to and reads from.
#[napi(js_name = "rustAnythingWireInit")]
pub fn rust_anything_wire_init(
    input: napi::bindgen_prelude::Uint8Array,
    output: napi::bindgen_prelude::Uint8Array,
) {
    WIRE.with(|w| *w.borrow_mut() = Some((input, output)));
}

/// Copies a result that did not fit into the (now larger) result buffer.
#[napi(js_name = "rustAnythingWireFlush")]
pub fn rust_anything_wire_flush() -> f64 {
    let bytes = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        let Some((_, output)) = w.as_mut() else {
            return -1.0;
        };
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = bytes.len().min(out.len());
        out[..n].copy_from_slice(&bytes[..n]);
        n as f64
    })
}

/// Reads `len` argument bytes, runs `f`, and writes its result; a negative return is the size
/// of a result that did not fit, kept for `rustAnythingWireFlush`.
fn wire_io(
    len: u32,
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len as usize).min(input.len());
        let mut w = wire::Writer::default();
        match run(|| f(&mut wire::Reader::new(&input[..len]), &mut w)) {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(wire::MISMATCH) => return Ok(f64::NAN),
            other => other?,
        }
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = w.0.len();
        if n > out.len() {
            PENDING.with(|p| *p.borrow_mut() = w.0);
            return Ok(-(n as f64));
        }
        out[..n].copy_from_slice(&w.0);
        Ok(n as f64)
    })
}

static S_READ_MCP_SERVER_VERSION_OUT: wire::Schema = wire::Schema::Dyn;

/// `readMcpServerVersion` over the binary wire.
#[napi(js_name = "readMcpServerVersionWire")]
pub fn read_mcp_server_version_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |_r, w| {
        let out = &port::read_mcp_server_version()?;
        wire::write_value(w, out, &S_READ_MCP_SERVER_VERSION_OUT)?;
        Ok(())
    })
}

static S_HANDLE_MCP_JSON_RPC_MESSAGE_0: wire::Schema = wire::Schema::Dyn;
static S_HANDLE_MCP_JSON_RPC_MESSAGE_OUT: wire::Schema = wire::Schema::Dyn;

/// `handleMcpJsonRpcMessage` over the binary wire.
#[napi(js_name = "handleMcpJsonRpcMessageWire")]
pub fn handle_mcp_json_rpc_message_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let msg: Value = wire::read_value(r, &S_HANDLE_MCP_JSON_RPC_MESSAGE_0)?;
        let server_version: Option<String> = r.opt_js(|r| r.string16())?;
        let out = &port::handle_mcp_json_rpc_message(msg, server_version)?;
        wire::write_value(w, out, &S_HANDLE_MCP_JSON_RPC_MESSAGE_OUT)?;
        Ok(())
    })
}

static S_IS_ONE_SHOT_CLI_PARENT_COMMAND_0: wire::Schema = wire::Schema::Dyn;
static S_IS_ONE_SHOT_CLI_PARENT_COMMAND_OUT: wire::Schema = wire::Schema::Dyn;

/// `isOneShotCliParentCommand` over the binary wire.
#[napi(js_name = "isOneShotCliParentCommandWire")]
pub fn is_one_shot_cli_parent_command_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let cmd_line: Value = wire::read_value(r, &S_IS_ONE_SHOT_CLI_PARENT_COMMAND_0)?;
        let out = &port::is_one_shot_cli_parent_command(cmd_line)?;
        wire::write_value(w, out, &S_IS_ONE_SHOT_CLI_PARENT_COMMAND_OUT)?;
        Ok(())
    })
}
