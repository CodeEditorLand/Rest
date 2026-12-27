//! # Fact::Scan::Parallel: bounded rayon execution for one scan
//!
//! ## Contract
//!
//! - Re-exports `Hosted::FactScan::Parallel::{Run, Threads}`.
//! - `Run(<Threads>, <Work>) -> R`: runs `Work` on a local rayon pool with
//!   `Threads` workers when `Threads > 0` and it differs from the current pool;
//!   otherwise runs `Work` on the process-wide pool.
//! - `Threads(<Configured>) -> usize`: the worker count a scan with that
//!   setting actually uses (`0` = the current pool's thread count).
//! - `MUST` bound the pool to
//!   `1..=Hosted::FactScan::Configuration::Max_Threads` (64); a pool that
//!   cannot be built falls back to the process-wide pool rather than failing
//!   the scan.
//!
//! ## Limits
//!
//! - A local pool is created per scan (threads start and stop with the scan);
//!   the default `0` keeps the existing process-wide pool and creates nothing.
//! - Parallel work inside `Work` uses the installed pool; results are merged by
//!   the caller in walk order, never in completion order.

pub use Hosted::FactScan::Parallel::{Run, Threads};
