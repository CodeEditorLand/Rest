//! # Extension::Builtin::Mode::Fn: read the staging mode from the environment
//!
//! ## Contract
//!
//! - `Fn() -> Enum`: parses `LandBuiltinExtensionMode` with `Mode::Parse::Fn`;
//!   an unset variable selects `Auto`.
//!
//! ## Limits
//!
//! - Reads the process environment only; no configuration file is consulted.

/// The mode `LandBuiltinExtensionMode` selects; unset means `Auto`.
pub fn Fn() -> Enum {
	match std::env::var("LandBuiltinExtensionMode") {
		Ok(Value) => super::Parse::Fn(&Value),

		Err(_) => Enum::Auto,
	}
}

use super::Enum::Enum;
