//! # Test::Build::Extension::Convert: CommonJS conversion of the compiled extension test outputs
//!
//! ## Contract
//!
//! - Declares the leaves: `Convert_Tree` (OXC ESM output to Rolldown CommonJS with preserved modules) and `Remove_Maps` (drop stale OXC maps).
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

pub mod Convert_Tree;

pub mod Remove_Maps;
