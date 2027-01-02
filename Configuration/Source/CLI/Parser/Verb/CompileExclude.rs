//! # CLI::Parser::Verb::CompileExclude: the default compile exclusions
//!
//! ## Contract
//!
//! - `Const`: projects `CLI::Parser::Registry::Default_Compile_Exclude::Const`, the
//!   default exclude list a `Compile` run skips.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant projection.

/// The default exclude list a `Compile` run skips; projects
/// `CLI::Parser::Registry::Default_Compile_Exclude::Const`.
pub const Const: &str = crate::CLI::Parser::Registry::Default_Compile_Exclude::Const;
