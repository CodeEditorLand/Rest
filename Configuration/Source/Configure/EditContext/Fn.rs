//! # Configure::EditContext::Fn: flip the option with a file-prefixed error
//!
//! ## Contract
//!
//! - `Fn(<Text>, <FilePath>) -> Result<Option<String>, Vec<String>>`: flips the
//!   `editContext` default and prefixes diagnostics with `<FilePath>`.
//! - Refuses a parse or patch error with `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - It delegates to `Flip` with the fixed `Property` name.

/// Flip the option's default, or report that there is nothing to flip.
///
/// # Errors
///
/// Returns the parser or patch diagnostics, each prefixed with `FilePath`,
/// when the text cannot be parsed or patched.
pub fn Fn(Text:&str, FilePath:&str) -> Result<Option<String>, Vec<String>> {
	Flip::Fn(Text, Property::Const).map_err(|Each| {
		Each.into_iter()
			.map(|Message| format!("{}: {}", FilePath, Message))
			.collect()
	})
}

use super::Flip;
use super::Property;
