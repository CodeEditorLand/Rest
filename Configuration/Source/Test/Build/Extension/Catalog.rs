//! # Test::Build::Extension::Catalog: the upstream extension test catalogs
//!
//! ## Contract
//!
//! - Declares the catalog leaves: `Compile` and `Compiles` (compile root row and table), `Suite` and `Suites` (suite row and table), `Carry` and `Carries` (fixture row and table) and `Runner` (runner closure list).
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

pub mod Carry;

pub mod Carries;

pub mod Compile;

pub mod Compiles;

pub mod Runner;

pub mod Suite;

pub mod Suites;
