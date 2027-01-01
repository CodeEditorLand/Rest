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
pub fn Fn() -> BuiltinModeEnum {

	match Hosted::Environment::Read::String("LandBuiltinExtensionMode") {
		Some(Value) => super::Parse::Fn(&Value),

		None => BuiltinModeEnum::Auto,
	}
}

use super::Enum::BuiltinModeEnum;
