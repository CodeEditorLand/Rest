//! # Compiler::Stage::Format: formatting and provenance for generated modules
//!
//! ## Contract
//!
//! - Declares `Formatted` (format one generated module and stamp its
//!   provenance) and `Stamp` (put the provenance banner above the module).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one step.

pub mod Formatted;

pub mod Stamp;
