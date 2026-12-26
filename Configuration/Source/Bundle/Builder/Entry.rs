//! # Bundle::Builder::Entry: entries the builder reads and compiles
//!
//! ## Contract
//!
//! - Declares the entry helpers: `Add` (add an entry point), `Collect` (the
//!   imports one entry names), `Imports` (the AST specifier walk `Collect`
//!   uses), `Compile` (one entry through `Compiler`) and `Destination` (the
//!   output path of one entry).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its operation.

pub mod Add;

pub mod Collect;

pub mod Compile;

pub mod Destination;

pub mod Imports;
