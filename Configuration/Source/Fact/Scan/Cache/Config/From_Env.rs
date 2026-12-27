//! # Fact::Scan::Cache::Config::From_Env: resolve the cache settings
//!
//! ## Contract
//!
//! - `Fn() -> Config::Struct`: the cache is off unless `LAND_FACT_CACHE` is
//!   truthy (`1`, `true`, `on`, `yes`, `enabled`, case-insensitive);
//!   `LAND_FACT_CACHE_DIR` overrides the directory; `LAND_FACT_CACHE_MAX_BYTES`
//!   overrides the byte budget; `LAND_FACT_SCAN_THREADS` sets the scan thread
//!   count (clamped `1..=64`, `0` or invalid = the global rayon pool).
//! - `MUST` default the directory to `<configured target>/fact-cache`:
//!   `$CARGO_TARGET_DIR/fact-cache` when set, else
//!   `<LandRoot>/Target/fact-cache` (ignored build output, never committed).
//!
//! ## Limits
//!
//! - Invalid numeric overrides fall back to the defaults.
//! - Reads the environment afresh; no value is cached process-wide.

/// Resolve the cache configuration from the environment.
pub fn Fn() -> super::Struct {
	let Enabled =
		std::env::var(super::Gate_Env).ok().is_some_and(|Value| Truthy(&Value));

	let Dir = std::env::var_os(super::Dir_Env)
		.filter(|Each| !Each.is_empty())
		.map(std::path::PathBuf::from)
		.unwrap_or_else(Default_Dir);

	let Max_Bytes = std::env::var(super::Max_Bytes_Env)
		.ok()
		.and_then(|Value| Value.trim().parse::<u64>().ok())
		.unwrap_or(super::Default_Max_Bytes);

	let Threads = std::env::var(super::Threads_Env)
		.ok()
		.and_then(|Value| Value.trim().parse::<usize>().ok())
		.filter(|Each| *Each > 0)
		.map(|Each| Each.min(super::Max_Threads))
		.unwrap_or(0);

	super::Struct {
		Enabled,

		Dir,

		Max_Bytes,

		Version:super::super::Version::Fn(),

		Threads,
	}
}

/// The truthy spellings of the gate.
fn Truthy(Value:&str) -> bool {
	matches!(
		Value.trim().to_ascii_lowercase().as_str(),
		"1" | "true" | "on" | "yes" | "enabled"
	)
}

/// The default cache directory under the configured target.
fn Default_Dir() -> std::path::PathBuf {
	if let Some(Target) =
		std::env::var_os("CARGO_TARGET_DIR").filter(|Each| !Each.is_empty())
	{
		return std::path::PathBuf::from(Target).join("fact-cache");
	}

	crate::Fact::Manifest::Land_Root().join("Target").join("fact-cache")
}
