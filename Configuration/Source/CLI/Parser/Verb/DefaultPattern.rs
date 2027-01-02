//! # CLI::Parser::Verb::DefaultPattern: the default entry suffix
//!
//! ## Contract
//!
//! - `Const`: projects `CLI::Parser::Registry::Default_Pattern::Const`, the default
//!   suffix an entry must carry.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant projection.

/// The default suffix an entry must carry; projects
/// `CLI::Parser::Registry::Default_Pattern::Const`.
pub const Const: &str = crate::CLI::Parser::Registry::Default_Pattern::Const;
