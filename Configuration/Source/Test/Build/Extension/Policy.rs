//! # Test::Build::Extension::Policy: the extension test compile policy
//!
//! ## Contract
//!
//! - Declares the policy leaves: `Config` (derive the extension compile config from the product config), `Fingerprint` (content digest) and `Version` (policy version constant).
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

pub mod Config;

pub mod Fingerprint;

pub mod Version;
