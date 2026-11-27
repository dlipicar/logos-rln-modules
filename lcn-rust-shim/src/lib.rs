//! lcn-rust-shim, standing in for logos-rust-sdk 0.3.0 (102f8677) under a Logos Core kit (G539).
//!
//! It carries only what the rln and lez crates and their hand-written `provider_gen.rs` name:
//! `LogosError`, `LogosModuleSDK::new().plugin(..)`, `PluginProxy::call_json_async[_with_timeout]`,
//! `Shutdown`, and the `args` helpers the dispatch uses. Outbound calls go to a C transport the Nim kit
//! installs (`lcn_shim_set_transport`), which sends them over the instance's Runtime route
//! (`invokeAsync`). Replies come back through `lcn_shim_reply` from any thread and run on the shim's own
//! callback thread, never inline, as the SDK delivers them on the Qt main thread. A call that cannot be
//! dispatched is answered inline, as the SDK does.

mod error;
pub mod args;
mod transport;

pub use error::LogosError;
pub use transport::{
    lcn_shim_reply, lcn_shim_set_transport, lcn_shim_shutdown, LogosModuleSDK, PluginProxy, Shutdown,
    REPLY_ERROR, REPLY_NO_CLIENT, REPLY_OK,
};

/// The abort rule, the same in every build profile (F8): a panic that reaches the shim's own threads, or
/// a provider handler run by a lane, ends the process. A release build already aborts (`panic = "abort"`);
/// a debug or test build would otherwise unwind into a C frame.
pub fn run_or_abort<R>(what: &str, f: impl FnOnce() -> R) -> R {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(_) => {
            eprintln!("lcn-rust-shim: panic in {what}; aborting");
            std::process::abort()
        }
    }
}
