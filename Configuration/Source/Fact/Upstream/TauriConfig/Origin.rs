//! # Fact::Upstream::TauriConfig::Origin: the stable key identity of one reflected row
//!
//! ## Contract
//!
//! - `Fn(<Key>) -> String`: returns `<Pointer>#<Key>`, the declaring config
//!   file plus the row's dotted key path (`app.windows[0].title`).
//! - `MUST` derive the origin from the key identity, never from a line number
//!   or text search, so the value survives config edits.
//!
//! ## Limits
//!
//! - Does not inspect the source file; `Fn` reads the config file and derives
//!   the keys.

/// The `<file>#<Key>` origin of one reflected config row.
pub fn Fn(Key: &str) -> String {
	format!("{}#{Key}", super::Pointer::Const)
}
