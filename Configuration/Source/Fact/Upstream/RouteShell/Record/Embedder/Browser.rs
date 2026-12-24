//! # Fact::Upstream::RouteShell::Embedder::Browser: the browser column value
//!
//! ## Contract
//!
//! - `Const: &str`: `browser`, the embedder identifier for every other shell.
//!
//! ## Limits
//!
//! - It is a row column value, not a shell name.

/// The embedder identifier for every other shell.
pub(super) const Const:&str = "browser";
