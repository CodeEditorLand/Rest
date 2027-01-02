//! # Inline::Runtime::Contract: the helper names and their compiled sources
//!
//! ## Contract
//!
//! - `Names`: the helpers the emitter can import.
//! - `Sources`: the helper sources, in the order of `Names`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Names;

pub mod Sources;

#[cfg(test)]
mod Tests;
