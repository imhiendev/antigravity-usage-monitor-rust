//! The Rust port of `sidecars/panel/standalone.mjs`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `runStandaloneCli` (`sidecars/panel/standalone.mjs:47`).
pub async fn run_standalone_cli(
    argv: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = &argv;
    unimplemented!("port `runStandaloneCli` from sidecars/panel/standalone.mjs")
}
