//! # Fact::Upstream::PromptLocations::Spelling::Key_Path: the row's path key
//!
//! ## Contract
//!
//! - `Const: &str`: the `path` key of a `{ path, source, storage }` row.
//!
//! ## Limits
//!
//! - It is the exact upstream spelling.

/// The object key of a row's path.
pub(crate) const Const: &str = "path";
