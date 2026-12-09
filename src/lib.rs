//! Effective-dated rule tables with two time axes: when a value applies
//! (`valid_*`) and when that version of it was known (`known_*`).
//!
//! The `asof-contract` CLI is built on this library; the same checks can be
//! run from Rust.

pub mod export;
pub mod history;
pub mod lint;
pub mod time_rules;
pub mod timeline;

/// The library version, also shown by the browser workbench.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
