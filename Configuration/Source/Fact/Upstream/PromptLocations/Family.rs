//! # Fact::Upstream::PromptLocations::Family: the family name of a folder constant row
//!
//! ## Contract
//!
//! - `Const: &str`: `Folder`, the `Family` value of a top-level folder constant
//!   row.
//! - `MUST` match the consumer's expected family name for folder rows
//!   (mechanism: `Common::Agent::Directory::Type::Row::Struct.Family`).
//!
//! ## Limits
//!
//! - A single constant; array rows use the declaring array's name instead.

/// The family name of a top-level folder constant row.
pub const Const: &str = "Folder";
