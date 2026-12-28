//! # Configuration::Request::Effective::Read: parse one JSON document
//!
//! ## Contract
//!
//! - `Fn(&Path) -> Option<serde_json::Value>`: parses one document, or `None`
//!   when it cannot be read or parsed.
//!
//! ## Limits
//!
//! - It does not distinguish a read failure from a parse failure.

/// Parse one document, or `None` when it cannot be read.
pub(super) fn Fn(Path:&Path) -> Option<serde_json::Value> {

	let Text = std::fs::read_to_string(Path).ok()?;

	serde_json::from_str(&Text).ok()
}

use std::path::Path;
