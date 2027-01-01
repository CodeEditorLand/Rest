//! # Fact::Upstream::PromptLocations::Spelling::Key_Storage: the row's storage key
//!
//! ## Contract
//!
//! - `Const: &str`: the `storage` key of a `{ path, source, storage }` row.
//!
//! ## Limits
//!
//! - It is the exact upstream spelling.

/// The object key of a row's storage.
pub(crate) const Const: &str = "storage";
