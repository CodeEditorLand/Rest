//! # CLI::Parser::Verb::DefaultExclude: the default walk exclusions
//!
//! ## Contract
//!
//! - `Const`: projects `CLI::Parser::Registry::Default_Exclude::Const`, the default
//!   path fragments the walk skips.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant projection.

/// The default path fragments the walk skips; projects
/// `CLI::Parser::Registry::Default_Exclude::Const`.
pub const Const: &str = crate::CLI::Parser::Registry::Default_Exclude::Const;
