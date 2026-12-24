//! # Compiler::Output: emit and write the generated JavaScript
//!
//! ## Contract
//!
//! - `Emit`: emits the generated code and source map.
//! - `Write`: writes the generated output and map.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Emit;

pub mod Write;
