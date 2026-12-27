//! # Fact::Scan::Cache::Config: opt-in gate, location and bounds of the cache
//!
//! ## Contract
//!
//! - `Struct`: whether the cache is enabled, its directory, its byte budget
//!   (`0` disables pruning), the collector version every key carries, and the
//!   scan thread count (`0` = the process-wide rayon pool).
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

/// Environment gate of the per-file scan cache.
pub const Gate_Env:&str = "LAND_FACT_CACHE";

/// Environment override of the cache directory.
pub const Dir_Env:&str = "LAND_FACT_CACHE_DIR";

/// Environment override of the cache byte budget.
pub const Max_Bytes_Env:&str = "LAND_FACT_CACHE_MAX_BYTES";

/// Environment override of the scan thread count.
pub const Threads_Env:&str = "LAND_FACT_SCAN_THREADS";

/// Default byte budget of the cache directory (512 MiB).
pub const Default_Max_Bytes:u64 = 512 * 1024 * 1024;

/// Upper bound on an explicit scan thread count.
pub const Max_Threads:usize = 64;

/// Configuration of one scan's per-file cache.
#[derive(Clone, Debug)]
pub struct Struct {
	/// Whether records are read and written.
	pub Enabled:bool,

	/// The cache directory (empty disables the cache).
	pub Dir:std::path::PathBuf,

	/// Byte budget enforced by the prune after a scan; `0` disables pruning.
	pub Max_Bytes:u64,

	/// The collector version every key and record carries.
	pub Version:String,

	/// Threads for the scan's rayon work; `0` uses the process-wide pool.
	pub Threads:usize,
}

impl Default for Struct {
	fn default() -> Self {
		Struct {
			Enabled:false,

			Dir:std::path::PathBuf::new(),

			Max_Bytes:Default_Max_Bytes,

			Version:super::Version::Fn(),

			Threads:0,
		}
	}
}
