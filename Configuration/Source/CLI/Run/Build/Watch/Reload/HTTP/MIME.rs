//! # CLI::Run::Build::Watch::Reload::HTTP::MIME: content type by extension
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> &'static str`: the content type for a file extension,
//!   defaulting to `application/octet-stream`.
//!
//! ## Limits
//!
//! - The extension is matched lowercase; unknown extensions are binary.

/// Content type by file extension.
pub(super) fn Fn(Path:&Path) -> &'static str {

	let Extension = Path
		.extension()
		.and_then(|Each| Each.to_str())
		.unwrap_or("")
		.to_ascii_lowercase();

	match Extension.as_str() {
		"js" | "mjs" | "cjs" => "application/javascript; charset=utf-8",

		"css" => "text/css; charset=utf-8",

		"json" | "map" => "application/json; charset=utf-8",

		"html" | "htm" => "text/html; charset=utf-8",

		"svg" => "image/svg+xml",

		"wasm" => "application/wasm",

		"txt" => "text/plain; charset=utf-8",

		"ttf" => "font/ttf",

		"otf" => "font/otf",

		"woff" => "font/woff",

		"woff2" => "font/woff2",

		"eot" => "application/vnd.ms-fontobject",

		"png" => "image/png",

		"jpg" | "jpeg" => "image/jpeg",

		"gif" => "image/gif",

		"webp" => "image/webp",

		"ico" => "image/x-icon",

		_ => "application/octet-stream",
	}
}

use std::path::Path;
