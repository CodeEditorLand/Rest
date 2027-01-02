//! # Rest::CLI::Parser::Registry::Default_Compile_Exclude: one authored CLI registry constant
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Default_Compile_Exclude` constant verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// The default `Compile --Exclude` value.
pub const Const: &str = "node_modules,.d.ts";


use std::fmt::Write as _;
