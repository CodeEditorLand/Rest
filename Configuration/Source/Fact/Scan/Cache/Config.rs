//! # Fact::Scan::Cache::Config: Rest's name for the shared cache configuration
//!
//! ## Contract
//!
//! - `Struct`: `Hosted::FactScan::Configuration::Struct` — whether the cache is
//!   enabled, its `Directory`, its byte budget (`0` disables pruning), the
//!   collector version every key carries, and the scan thread count (`0` = the
//!   process-wide rayon pool).
//! - `From_Env::Fn()`: resolves the gate and every override from the
//!   environment with safe defaults: off, `<configured target>/fact-cache`, 512
//!   MiB, the collector version and the global rayon pool.
//! - `MUST` keep the cache outside the committed tree: the default directory is
//!   `<LandRoot>/Target/fact-cache` (or `$CARGO_TARGET_DIR/fact-cache`), both
//!   ignored build output.
//!
//! ## Limits
//!
//! - Reads the process environment on every call; nothing is cached
//!   process-wide, so tests and embedders pass an explicit `Struct`.
//! - An invalid numeric override falls back to the default rather than refusing
//!   the scan.

pub mod From_Env;

pub use Hosted::FactScan::Configuration::{
	Default_Max_Bytes,
	Directory_Env,
	Gate_Env,
	Max_Bytes_Env,
	Max_Threads,
	Struct,
	Threads_Env,
};
