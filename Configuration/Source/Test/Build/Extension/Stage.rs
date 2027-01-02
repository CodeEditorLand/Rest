//! # Test::Build::Extension::Stage: staging file operations for the extension-host suites
//!
//! ## Contract
//!
//! - Declares the leaves: `Clean` (remove stale outputs), `Copy_One` (one verbatim file), `Carry` (fixtures and runner closure), `Collect_Js` (recursive `.js` collection) and `Copy_Js` (copy `.js` files back from conversion).
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

pub mod Carry;

pub mod Clean;

pub mod Collect_Js;

pub mod Copy_Js;

pub mod Copy_One;
