//! # Test::Build::Extension::Syntax::Detector: the ESM detector state and its Visit implementation
//!
//! ## Contract
//!
//! - Declares the leaves: `State` (the `Found` flag struct) and `ImplVisit` (the `Visit` implementation).
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

pub mod ImplVisit;

pub mod State;
