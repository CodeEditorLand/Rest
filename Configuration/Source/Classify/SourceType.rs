//! # Classify::SourceType: the language a file path names
//!
//! ## Contract
//!
//! - `Fn(FilePath: &str) -> SourceType`: maps the extension from
//!   `Classify::Extension::Fn` to `ts()`/`tsx()`/`mjs()`/`cjs()`/`jsx()` or
//!   `unambiguous()` for `js` and unknown or missing extensions.
//! - `MUST` be the crate's one extension-to-`SourceType` mapping (mechanism:
//!   shared `Classify::Extension::Fn` call).
//! - Refuses an `ends_with` test: the extension is read as a path component
//!   (mechanism: `Path::extension`).
//!
//! ## Limits
//!
//! - It does not inspect file contents and is case-sensitive.
//! - Unknown extensions fall back to unambiguous JavaScript, never TypeScript.

use oxc_span::SourceType;

/// The source type the file's extension names.
pub fn Fn(FilePath:&str) -> SourceType {
	let Extension =
		super::Extension::Fn(std::path::Path::new(FilePath)).unwrap_or("");

	match Extension {
		"ts" | "mts" => SourceType::ts(),

		"tsx" => SourceType::tsx(),

		"mjs" => SourceType::mjs(),

		"cjs" => SourceType::cjs(),

		"js" => SourceType::unambiguous(),

		"jsx" => SourceType::jsx(),

		_ => SourceType::unambiguous(),
	}
}
