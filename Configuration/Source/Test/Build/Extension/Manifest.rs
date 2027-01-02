//! # Test::Build::Extension::Manifest: the additive extensions manifest block
//!
//! ## Contract
//!
//! - Declares the leaves: `Compile_Of` (compile root lookup by id) and `Manifest_Value` (the additive `extensions` block).
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

pub mod Compile_Of;

pub mod Manifest_Value;
