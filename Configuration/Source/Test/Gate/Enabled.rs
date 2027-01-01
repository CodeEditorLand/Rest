//! # Test::Gate::Enabled: whether upstream test staging is on
//!
//! ## Contract
//!
//! - `Fn() -> bool`: true only when `LandTestMode` is `1`, `on`, `true` or
//!   `yes` after trimming and ASCII lower-casing; unset or any other value is
//!   false.
//! - `Parse(<Value>) -> bool`: the same truth table without reading the process
//!   environment, so `Test::Gate::Tests` can exercise the off path.
//!
//! ## Limits
//!
//! - Reads the Rest process environment; the app under test is not consulted.
//! - `Flag!` is deliberately not used: it accepts only the literal `true`,
//!   while this gate is spelled `LandTestMode=1` in the documented commands.
//! - This is the single gate for every test-stage behaviour: `Server::Run::Fn`
//!   reads it once and calls `Test::Stage::Run::Fn` only when it is true, so
//!   discovery, compile, fixture carry, rewrite and harness staging never run
//!   in a default build.
//!
//! Because: test staging must be opt-in at run time so the default `Rest
//! Server` output never carries test modules or the harness.

/// Whether upstream VS Code test staging is enabled.
pub fn Fn() -> bool {
	Parse(
		&Hosted::Environment::Read::String("LandTestMode").unwrap_or_default(),
	)
}

/// Parse one `LandTestMode` value without reading the process environment.
pub fn Parse(Value: &str) -> bool {
	matches!(
		Value.trim().to_ascii_lowercase().as_str(),
		"1" | "on" | "true" | "yes"
	)
}
