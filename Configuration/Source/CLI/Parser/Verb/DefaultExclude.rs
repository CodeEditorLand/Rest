//! # CLI::Parser::Verb::DefaultExclude: the default walk exclusions
//!
//! ## Contract
//!
//! - `Const`: the default path fragments the walk skips.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant.

/// The default path fragments the walk skips.
pub const Const: &str = "node_modules";
