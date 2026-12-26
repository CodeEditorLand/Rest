//! # Classify::Extension: the extension a path names
//!
//! ## Contract
//!
//! - `Fn(&Path) -> Option<&str>`: returns the path's extension without its dot,
//!   or `None` when there is none or it is not valid UTF-8.
//! - `MUST NOT` fold case: extensions are returned as written (mechanism: raw
//!   `OsStr` extension).
//! - Refuses a guess: no extension is `None`, never an empty string (mechanism:
//!   `Option`).
//!
//! ## Limits
//!
//! - It does not validate that the extension is a known source extension.

/// The extension the path names, without its dot.
pub fn Fn(Path:&std::path::Path) -> Option<&str> {

	Path.extension().and_then(|Each| Each.to_str())
}
