//! # Fact::Upstream::Contribution::Projection::Constant::Source_Path: repository-relative shared knowledge store path
//!
//! ## Contract
//!
//! - `Const`: `Target/Knowledge.redb`.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// Repository-relative path of the shared knowledge store the projection
/// folds: the typed `Store::Upstream::Contribution*` rows plus the typed
/// command, menu, keybinding and route rows.
pub const Const: &str = Common::Profile::Layout::Build::StoreFile::Const;
