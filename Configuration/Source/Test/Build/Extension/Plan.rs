//! # Test::Build::Extension::Plan: deterministic discovery and source hashing of extension test sources
//!
//! ## Contract
//!
//! - Declares the plan leaves: `Entry` (internal plan row), `Plan` (walk and hash every compile root), `Output_Relative` (output extension mapping) and `Suite_Of` (suite ownership for a source path).
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

pub mod Entry;

pub mod Output_Relative;

pub mod Plan;

pub mod Suite_Of;
