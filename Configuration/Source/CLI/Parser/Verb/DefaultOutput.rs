//! # CLI::Parser::Verb::DefaultOutput: the default walk output directory
//!
//! ## Contract
//!
//! - `Const`: the default directory a `Walk` run writes its compiled files
//!   under.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant.

/// The default directory a `Walk` run writes its compiled files under.
pub const Const: &str = "Target/Walk";
