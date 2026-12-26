//! # Test::Gate::Enabled: whether upstream test staging is on
//!
//! ## Contract
//!
//! - `Fn() -> bool`: true only when `LandTestMode` is `1`, `on`, `true` or
//!   `yes` after trimming and ASCII lower-casing; unset or any other value is
//!   false.
//!
//! ## Limits
//!
//! - Reads the Rest process environment; the app under test is not consulted.
//! - `Flag!` is deliberately not used: it accepts only the literal `true`,
//!   while this gate is spelled `LandTestMode=1` in the documented commands.
//!
//! Because: test staging must be opt-in at run time so the default `Rest
//! Server` output never carries test modules or the harness.

/// Whether upstream VS Code test staging is enabled.
pub fn Fn() -> bool {

	let Value = std::env::var("LandTestMode").unwrap_or_default();

	matches!(
		Value.trim().to_ascii_lowercase().as_str(),

		"1" | "on" | "true" | "yes"
	)
}
