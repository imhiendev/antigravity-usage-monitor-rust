//! The Rust port of `sidecars/panel/bridge-daemon.mjs`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Port of `startBridgeDaemon` (`sidecars/panel/bridge-daemon.mjs:15`).
pub async fn start_bridge_daemon() -> Result<serde_json::Value, String> {
    unimplemented!("port `startBridgeDaemon` from sidecars/panel/bridge-daemon.mjs")
}
