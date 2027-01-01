//! # Classify::SourceType: the language a file path names
//!
//! ## Contract
//!
//! - `Fn(FilePath: &str) -> SourceType`: maps the extension from the one shared
//!   `Syntactic::TypeScript::SourceType::Fn::Fn` mapping, falling back to
//!   `unambiguous()` for an unknown or missing extension.
//! - `MUST NOT` restate the extension table: `Syntactic` owns the one
//!   extension-to-`SourceType` mapping (mechanism: delegation).
//! - Refuses an `ends_with` test: the extension is read as a path component
//!   (mechanism: `Path::extension` inside `Syntactic`).
//!
//! ## Limits
//!
//! - It does not inspect file contents and is case-sensitive.
//! - Unknown extensions fall back to unambiguous JavaScript, never TypeScript.

/// The source type the file's extension names.
pub fn Fn(FilePath: &str) -> SourceType {
	Syntactic::TypeScript::SourceType::Fn::Fn(std::path::Path::new(FilePath))
		.unwrap_or_else(SourceType::unambiguous)
}

use Syntactic::TypeScript::Oxc::SourceType;
