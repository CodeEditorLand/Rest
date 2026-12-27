//! # Fact::Scan::Parallel: bounded rayon execution for one scan
//!
//! ## Contract
//!
//! - `Run(<Threads>, <Work>) -> R`: runs `Work` on a local rayon pool with
//!   `Threads` workers when `Threads > 0` and it differs from the current pool;
//!   otherwise runs `Work` on the process-wide pool.
//! - `Threads(<Configured>) -> usize`: the worker count a scan with that
//!   setting actually uses (`0` = the current pool's thread count).
//! - `MUST` bound the pool to `1..=Cache::Config::Max_Threads`; a pool that
//!   cannot be built falls back to the process-wide pool rather than failing
//!   the scan.
//!
//! ## Limits
//!
//! - A local pool is created per scan (threads start and stop with the scan);
//!   the default `0` keeps the existing process-wide pool and creates nothing.
//! - Parallel work inside `Work` uses the installed pool; results are merged by
//!   the caller in walk order, never in completion order.

/// Run `Work` on the scan's bounded pool.
pub fn Run<R:Send>(Threads:usize, Work:impl FnOnce() -> R + Send) -> R {
	let Threads = Threads.min(super::Cache::Config::Max_Threads);

	if Threads == 0 || Threads == rayon::current_num_threads() {
		return Work();
	}

	match rayon::ThreadPoolBuilder::new().num_threads(Threads).build() {
		Ok(Pool) => Pool.install(Work),

		Err(_) => Work(),
	}
}

/// The worker count a scan with `Configured` threads actually uses.
pub fn Threads(Configured:usize) -> usize {
	if Configured == 0 {
		rayon::current_num_threads()
	} else {
		Configured.min(super::Cache::Config::Max_Threads)
	}
}
