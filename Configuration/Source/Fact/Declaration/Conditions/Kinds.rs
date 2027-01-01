//! # Fact::Declaration::Conditions::Kinds: the condition identifiers that name a host question
//!
//! ## Contract
//!
//! - `Const: &[&str]`: the identifiers that name a host question (`isWindows`,
//!   `isMacintosh`, `isLinux`, `isWeb`, `isNative`).
//!
//! ## Limits
//!
//! - It is a fixed list; a new host predicate is not recognised until added.

/// The condition identifiers that name a host question.
pub(super) const Const: &[&str] =
	&["isWindows", "isMacintosh", "isLinux", "isWeb", "isNative"];
