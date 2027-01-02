//! # CLI::Parser::Verb::DefaultRoot: the default walk root
//!
//! ## Contract
//!
//! - `Const`: projects `CLI::Parser::Registry::Default_Root`, the default
//!   directory the walk starts from.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant projection.

/// The default directory the walk starts from; projects
/// `CLI::Parser::Registry::Default_Root`.
pub const Const: &str = crate::CLI::Parser::Registry::Default_Root::Const;