//! # Rest::CLI::Parser::Registry::Owner_Validated_Value_Flags: one authored CLI registry constant
//!
//! ## Contract
//!
//! - `Const`: the former `Registry::Owner_Validated_Value_Flags` constant verbatim.
//!
//! ## Limits
//!
//! - Data leaf only.

/// Closed-value flags whose clap arguments intentionally stay free-form.
///
/// `Bundle --Format/--Platform` are validated case-insensitively by
/// `CLI::Run::Build::Bundle::Fn` (which returns its own unknown-value errors);
/// keeping them free-form preserves parse/help/error bytes while
/// `Validate_Invocation`, completions and the registry tests still enforce
/// their closed `Flag.Values`. All other closed-value flags must declare
/// matching clap possible values.
pub const Const: &[(&str, &str)] =
	&[("Bundle", "Format"), ("Bundle", "Platform")];


use std::fmt::Write as _;
