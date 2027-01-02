//! # Test::Build::Extension::Report: what one extension test staging pass produced
//!
//! ## Contract
//!
//! - Declares the report leaves: `Model` (the report struct), `Empty`, `Tests`, `Helpers`, `Generated`, `Compiled` and `Is_Empty` (its methods).
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

pub mod Compiled;

pub mod Empty;

pub mod Generated;

pub mod Helpers;

pub mod Is_Empty;

pub mod Model;

pub mod Tests;
