//! # Extension::Builtin::Mode::Offline: whether network access is disabled
//!
//! ## Contract
//!
//! - `Fn() -> bool`: true exactly when `LandBuiltinExtensionOffline` trims and
//!   lowercases to `1`, `on`, `true` or `yes`; unset or any other value is
//!   false.
//!
//! ## Limits
//!
//! - Only gates the staging stage's gallery request; it does not change
//!   unrelated Rest network or build behaviour.

/// Whether `LandBuiltinExtensionOffline` disables gallery requests.
pub fn Fn() -> bool {

	matches!(
		Hosted::Environment::Read::String("LandBuiltinExtensionOffline")
			.unwrap_or_default()
			.trim()
			.to_ascii_lowercase()
			.as_str(),

		"1" | "on" | "true" | "yes"
	)
}
