//! # Fact::Upstream::RouteShell::Embedder: the embedder a route's shell names
//!
//! ## Contract
//!
//! - `Fn(<Shell>) -> String`: `desktop` for an `Electron` or `Tauri` shell,
//!   `browser` for every other shell and for an absent one.
//! - `MUST` answer `desktop` only for the two desktop shells (mechanism:
//!   `match` on the shell name).
//!
//! ## Limits
//!
//! - Reads only the `Shape.Shell` string; a missing or unknown shell falls back
//!   to `browser`.
//! - The two identifiers are the row's column values, not shell names.

pub mod Browser;

pub mod Desktop;

pub mod Fn;
