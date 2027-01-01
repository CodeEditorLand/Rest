//! # Fact::Upstream::PromptLocations::Spelling::Key_Source: the row's source key
//!
//! ## Contract
//!
//! - `Const: &str`: the `source` key of a `{ path, source, storage }` row.
//!
//! ## Limits
//!
//! - It is the exact upstream spelling.

/// The object key of a row's source.
pub(crate) const Const: &str = "source";
