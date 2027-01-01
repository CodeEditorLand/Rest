//! # Extension::Builtin::Mode::Parse: parse one mode spelling
//!
//! ## Contract
//!
//! - `Fn(&str) -> Enum`: trims and lowercases `Value`; `off`, `0`, `false`,
//!   `no` select `Off`; `cache`, `offline` select `Cache`; `require`, `strict`
//!   select `Require`; everything else, including empty text, selects `Auto`.
//!
//! ## Limits
//!
//! - Never fails: an unknown spelling is treated as the safe default `Auto`.

/// Parse one mode spelling.
pub fn Fn(Value: &str) -> BuiltinModeEnum {
	match Value.trim().to_ascii_lowercase().as_str() {
		"off" | "0" | "false" | "no" => BuiltinModeEnum::Off,

		"cache" | "offline" => BuiltinModeEnum::Cache,

		"require" | "strict" => BuiltinModeEnum::Require,

		_ => BuiltinModeEnum::Auto,
	}
}

use super::Enum::BuiltinModeEnum;
