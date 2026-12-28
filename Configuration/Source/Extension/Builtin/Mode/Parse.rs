//! # Extension::Builtin::Mode::Parse: parse one mode spelling
//!
//! ## Contract
//!
//! - `Fn(&str) -> Enum`: trims and lowercases `Value`; `off`, `0`, `false`,
//!   `no` select `Off`; `cache`, `offline` select `Cache`; `require`,
//!   `strict` select `Require`; everything else, including empty text,
//!   selects `Auto`.
//!
//! ## Limits
//!
//! - Never fails: an unknown spelling is treated as the safe default `Auto`.

/// Parse one mode spelling.
pub fn Fn(Value:&str) -> Enum {
	match Value.trim().to_ascii_lowercase().as_str() {
		"off" | "0" | "false" | "no" => Enum::Off,

		"cache" | "offline" => Enum::Cache,

		"require" | "strict" => Enum::Require,

		_ => Enum::Auto,
	}
}

use super::Enum::Enum;
