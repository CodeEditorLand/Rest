//! # Fact::RouteShell::Embedder: the embedder a route's shell names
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
//!
//! Implementation detail: `Desktop` and `Browser` are the two column values,
//! used only by `Fn`.

/// The embedder identifier for Electron and Tauri shells.
const Desktop:&str = "desktop";

/// The embedder identifier for every other shell.
const Browser:&str = "browser";

/// The embedder identifier for a route's `Shape.Shell`.
pub fn Fn(Shell:Option<&str>) -> String {
	match Shell {
		Some("Electron") | Some("Tauri") => Desktop.to_string(),

		_ => Browser.to_string(),
	}
}
