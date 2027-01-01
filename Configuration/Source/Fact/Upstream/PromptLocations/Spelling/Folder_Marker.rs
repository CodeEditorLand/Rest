//! # Fact::Upstream::PromptLocations::Spelling::Folder_Marker: the folder constant marker
//!
//! ## Contract
//!
//! - `Const: &str`: the marker a constant name carries when it names a folder
//!   (`_FOLDER`).
//!
//! ## Limits
//!
//! - A constant without the marker stays in the table but is not a path row.

/// The marker a constant name carries when it names a folder.
pub(crate) const Const: &str = "_FOLDER";
