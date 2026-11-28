//! JS bindings for `sidecars/panel/cli-statusline.mjs`: generated from the signatures in `port.rs` by rust-anything.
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

/// `resolveCliLocalSessionMetrics`.
#[napi(js_name = "resolveCliLocalSessionMetrics")]
pub fn resolve_cli_local_session_metrics(arg0: String) -> napi::Result<String> {
    run(move || {
        let arg0 = crate::js::from_json(&arg0)?;
        let out = port::resolve_cli_local_session_metrics(arg0)?;
        crate::js::to_json(&out)
    })
}

/// `parseCliStatusLineArgs`.
#[napi(js_name = "parseCliStatusLineArgs")]
pub fn parse_cli_status_line_args(argv: String) -> napi::Result<String> {
    run(move || {
        let argv = crate::js::from_json(&argv)?;
        let out = port::parse_cli_status_line_args(argv)?;
        crate::js::to_json(&out)
    })
}

/// `buildPersistableStatusLineFlags`.
#[napi(js_name = "buildPersistableStatusLineFlags")]
pub fn build_persistable_status_line_flags(parsed: String) -> napi::Result<String> {
    run(move || {
        let parsed = crate::js::from_json(&parsed)?;
        let out = port::build_persistable_status_line_flags(parsed)?;
        crate::js::to_json(&out)
    })
}

/// `buildMergedCliCapsuleContext`.
#[napi(js_name = "buildMergedCliCapsuleContext")]
pub fn build_merged_cli_capsule_context(arg0: String) -> napi::Result<String> {
    run(move || {
        let arg0 = crate::js::from_json(&arg0)?;
        let out = port::build_merged_cli_capsule_context(arg0)?;
        crate::js::to_json(&out)
    })
}

/// `runCliStatusLineMain`.
#[napi(js_name = "runCliStatusLineMain")]
pub async fn run_cli_status_line_main(argv: String) -> napi::Result<String> {
    run_async(async move {
        let argv = crate::js::from_json(&argv)?;
        let out = port::run_cli_status_line_main(argv).await?;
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

static S_RESOLVE_CLI_LOCAL_SESSION_METRICS_0: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_CLI_LOCAL_SESSION_METRICS_OUT: wire::Schema = wire::Schema::Dyn;

/// `resolveCliLocalSessionMetrics` over the binary wire.
#[napi(js_name = "resolveCliLocalSessionMetricsWire")]
pub fn resolve_cli_local_session_metrics_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let arg0: serde_json::Value = wire::read_value(r, &S_RESOLVE_CLI_LOCAL_SESSION_METRICS_0)?;
        let out = &port::resolve_cli_local_session_metrics(arg0)?;
        wire::write_value(w, out, &S_RESOLVE_CLI_LOCAL_SESSION_METRICS_OUT)?;
        Ok(())
    })
}

static S_PARSE_CLI_STATUS_LINE_ARGS_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseCliStatusLineArgs` over the binary wire.
#[napi(js_name = "parseCliStatusLineArgsWire")]
pub fn parse_cli_status_line_args_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let argv: Option<serde_json::Value> =
            serde_json::from_value(wire::read_dyn(r)?).map_err(|e| format!("TypeError: {e}"))?;
        let out = &port::parse_cli_status_line_args(argv)?;
        wire::write_value(w, out, &S_PARSE_CLI_STATUS_LINE_ARGS_OUT)?;
        Ok(())
    })
}

static S_BUILD_PERSISTABLE_STATUS_LINE_FLAGS_0: wire::Schema = wire::Schema::Dyn;
static S_BUILD_PERSISTABLE_STATUS_LINE_FLAGS_OUT: wire::Schema = wire::Schema::Dyn;

/// `buildPersistableStatusLineFlags` over the binary wire.
#[napi(js_name = "buildPersistableStatusLineFlagsWire")]
pub fn build_persistable_status_line_flags_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let parsed: serde_json::Value =
            wire::read_value(r, &S_BUILD_PERSISTABLE_STATUS_LINE_FLAGS_0)?;
        let out = &port::build_persistable_status_line_flags(parsed)?;
        wire::write_value(w, out, &S_BUILD_PERSISTABLE_STATUS_LINE_FLAGS_OUT)?;
        Ok(())
    })
}

static S_BUILD_MERGED_CLI_CAPSULE_CONTEXT_OUT: wire::Schema = wire::Schema::Dyn;

/// `buildMergedCliCapsuleContext` over the binary wire.
#[napi(js_name = "buildMergedCliCapsuleContextWire")]
pub fn build_merged_cli_capsule_context_wire(len: u32) -> napi::Result<f64> {
    wire_io(len, |r, w| {
        let arg0: Option<serde_json::Value> =
            serde_json::from_value(wire::read_dyn(r)?).map_err(|e| format!("TypeError: {e}"))?;
        let out = &port::build_merged_cli_capsule_context(arg0)?;
        wire::write_value(w, out, &S_BUILD_MERGED_CLI_CAPSULE_CONTEXT_OUT)?;
        Ok(())
    })
}
