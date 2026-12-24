//! # Fact::Upstream::RouteShell::Embedder::Desktop: the desktop column value
//!
//! ## Contract
//!
//! - `Const: &str`: `desktop`, the embedder identifier for Electron and Tauri
//!   shells.
//!
//! ## Limits
//!
//! - It is a row column value, not a shell name.

/// The embedder identifier for Electron and Tauri shells.
pub(super) const Const:&str = "desktop";
