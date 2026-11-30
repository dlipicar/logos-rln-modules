//! Stand-in `logos-rust-sdk` 0.3.0 for the RLN acceptance port onto `logos-sdk-rust`
//! (stepSDK-plan §5, §6.5; DECISIONS G603, G605).
//!
//! Carries only what the unchanged upstream `logos-rln-module` and `logos-lez-rln-module` crates
//! and their module-local `provider_gen.rs` adapters name: `LogosError`, `LogosModuleSDK`,
//! `PluginProxy`, `Shutdown`, `args`, plus a re-export of `logos_sdk` so bindings rendered with
//! `--sdk-path ::logos_rust_sdk::logos_sdk` compile inside edition 2021 crates.
//!
//! No `lp_*` symbols and no C transport (`lcn_shim_*`): outbound calls go directly through the
//! pure-Rust transport hook installed by `rln_module`'s adapter over `logos_sdk::consumer::RouteSet`.

#![deny(unsafe_code)]

pub use logos_sdk;

pub mod args;
mod error;
mod transport;

pub use error::LogosError;
pub use transport::{
    install_transport, shutdown_transport, LogosModuleSDK, PendingReply, PluginProxy,
    ReplyCallback, Shutdown, TransportFn,
};
