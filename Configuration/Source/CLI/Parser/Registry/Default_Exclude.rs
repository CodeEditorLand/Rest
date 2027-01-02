//! # Rest::CLI::Parser::Registry::Default_Exclude: one authored CLI registry constant
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Default_Exclude` constant verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The default `Walk --Exclude` value.
pub const Const: &str = "node_modules";


use std::fmt::Write as _;
