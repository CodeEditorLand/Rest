//! # Prerequisite::ExtensionPoint::Contract: the descriptor keys and the found shape
//!
//! ## Contract
//!
//! - `PropertyName`: the property a descriptor names the extension point with.
//! - `MethodName`: the method that registers one.
//! - `Found`: what one pass found - the names it read and the unresolved
//!   descriptors it saw.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Found;

pub mod MethodName;

pub mod PropertyName;
