//! # Test::Stage::Layer: the upstream layer a module id belongs to
//!
//! ## Contract
//!
//! - `Fn(<Module>) -> &'static str`: the segment after the first `test` segment
//!   of a module id - `common`, `browser`, `node`, `electron` (any `electron*`
//!   segment) or `unknown`.
//!
//! ## Limits
//!
//! - A module id without a `test` segment, or one whose next segment is not one
//!   of the known layers, is `unknown`; it is still listed and runnable.
//! - Only the first `test` segment counts, so a nested `test` directory inside
//!   a layer does not change the layer.
//!
//! Because: the manifest and the report both name the upstream layer, and
//! the driver's host choice (workbench iframe versus Node) keys on it.

/// The upstream layer of a test module id.
pub fn Fn(Module: &str) -> &'static str {
	let Segments: Vec<&str> = Module.split('/').collect();

	let Some(Index) = Segments.iter().position(|Each| *Each == "test") else {
		return "unknown";
	};

	let Next = Segments.get(Index + 1).copied().unwrap_or("");

	match Next {
		"common" => "common",

		"browser" => "browser",

		"node" => "node",

		_ if Next.starts_with("electron") => "electron",

		_ => "unknown",
	}
}
