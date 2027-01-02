//! # CLI::Parser::Verb::DefaultOutput: the default walk output directory
//!
//! ## Contract
//!
//! - `Const`: projects `CLI::Parser::Registry::Default_Output::Const`, the default
//!   directory a `Walk` run writes its compiled files under.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant projection.

/// The default directory a `Walk` run writes its compiled files under; projects
/// `CLI::Parser::Registry::Default_Output::Const`.
pub const Const: &str = crate::CLI::Parser::Registry::Default_Output::Const;
