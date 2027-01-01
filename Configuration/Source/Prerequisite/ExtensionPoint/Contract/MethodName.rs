//! # Prerequisite::ExtensionPoint::Contract::MethodName: the registration method
//!
//! ## Contract
//!
//! - `Const: &str`: the method that registers one extension point
//!   (`registerExtensionPoint`).
//!
//! ## Limits
//!
//! - It is the exact upstream method name.

/// The method that registers one.
pub(crate) const Const: &str = "registerExtensionPoint";
