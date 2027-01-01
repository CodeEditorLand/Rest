//! # Prerequisite::ExtensionPoint::Contract::PropertyName: the descriptor property
//!
//! ## Contract
//!
//! - `Const: &str`: the property a descriptor names the extension point with
//!   (`extensionPoint`).
//!
//! ## Limits
//!
//! - It is the exact upstream property name.

/// The property a descriptor names the extension point with.
pub(crate) const Const: &str = "extensionPoint";
