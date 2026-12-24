//! # Compiler::Stage: the parse, transform and generate stages
//!
//! ## Contract
//!
//! - `Compile`: compiles one source text into the given output path.
//! - `Format`: formats the generated JavaScript.
//! - `Generate`: generates output from the transformed program.
//! - `Parse`: parses one source text through parse, transform and generate.
//! - `Transform`: transforms the parsed program.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Compile;

pub mod Format;

pub mod Generate;

pub mod Parse;

pub mod Transform;
