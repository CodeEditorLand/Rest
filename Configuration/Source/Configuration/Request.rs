//! # Configuration::Request: what one compile asks for and under what options
//!
//! ## Contract
//!
//! - `Compile`: what the `compile` verb asks for.
//! - `Compiler`: the compiler's own options.
//! - `Effective`: the upstream declaration a tree carries, with each value's
//!   origin.
//! - `Profile`: the compiler options one tree is compiled under, with its
//!   declaration.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Compile;

pub mod Compiler;

pub mod Effective;

pub mod Profile;
