//! # Configuration::Stage: the per-stage option shapes
//!
//! ## Contract
//!
//! - `Bundle`: the bundler options.
//! - `Generate`: the code generator options.
//! - `NLS`: the localization options.
//! - `Parse`: the parser options.
//! - `Transform`: the transformer options.
//! - `Worker`: the worker options.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Bundle;

pub mod Generate;

pub mod NLS;

pub mod Parse;

pub mod Transform;

pub mod Worker;
