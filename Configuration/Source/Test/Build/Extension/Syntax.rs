//! # Test::Build::Extension::Syntax: static ESM and use-strict syntax checks for converted modules
//!
//! ## Contract
//!
//! - Declares the leaves: `Has_Esm_Syntax` (AST ESM detector with malformed fallback), `Esm_Heuristic` (line-scan fallback), `Detector` (`State` and `ImplVisit`), `Has_Strict_Directive` (directive predicate) and `Ensure_Strict` (prepend directive).
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

pub mod Detector;

pub mod Ensure_Strict;

pub mod Esm_Heuristic;

pub mod Has_Esm_Syntax;

pub mod Has_Strict_Directive;
