//! # CLI::Parser::Verb::CompileExclude: the default compile exclusions
//!
//! ## Contract
//!
//! - `Const`: the default exclude list a `Compile` run skips.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant.

/// The default exclude list a `Compile` run skips.
pub const Const: &str = "node_modules,.d.ts";
