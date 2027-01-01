//! # Fact::Scan::Cache::Config::From_Env: resolve the cache settings
//!
//! ## Contract
//!
//! - `Fn() -> Hosted::FactScan::Configuration::Struct`: delegates to
//!   `Hosted::FactScan::Configuration::Resolve::Fn` with the Rest default
//!   directory `Hosted::Cache::Layout::Directory(LandRoot, Kind::Fact)`
//!   (`<Hosted::Cache::Shared::Root(LandRoot)>/fact-cache`, the shared
//!   main-checkout `Target/build-reactor/fact-cache` holding the Store-owned
//!   `records.redb` cache database) and `Cache::Version::Fn()`.
//! - `MUST` keep the Rest defaults: the gate is on unless `LAND_FACT_CACHE`
//!   names a false value, `LAND_FACT_CACHE_DIR` overrides the directory,
//!   `LAND_FACT_CACHE_MAX_BYTES` overrides the byte budget,
//!   `LAND_FACT_SCAN_THREADS` clamps the scan thread count to `1..=64` and the
//!   commit batch bounds keep the Hosted defaults.
//!
//! ## Limits
//!
//! - Invalid numeric overrides fall back to the defaults.
//! - Reads the environment afresh; no value is cached process-wide.

/// Resolve the cache configuration from the environment.
pub fn Fn() -> Hosted::FactScan::Configuration::FactScanConfigurationRow {

	let Fallback = Hosted::Cache::Layout::Directory(
		&crate::Fact::Manifest::Land_Root(),

		Hosted::Cache::Layout::Kind::Fact,
	);

	Hosted::FactScan::Configuration::Resolve::Fn(
		&Fallback,

		&super::super::Version::Fn(),
	)
}
