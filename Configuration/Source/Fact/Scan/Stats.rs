//! # Fact::Scan::Stats: typed counters and phase timings of one scan
//!
//! ## Contract
//!
//! - `Struct`: re-exported `Hosted::FactScan::Stats::Struct` — the shared typed
//!   statistics: candidate files, outcome coverage (`Scanned`, `Skipped`),
//!   cache hits and misses (`Cached`, `Parsed`), symbol pre-pass hits and
//!   parses (`Symbols_Cached`, `Symbols_Parsed`), bytes read and bytes served
//!   from the cache, cache writes/errors/pruned records, whether the cache was
//!   enabled, the thread count and the milliseconds of the read, symbol,
//!   collect and merge phases.
//! - `Line()`: one tab-free `key=value` line for the CLI (`scan\t...`).
//! - `MUST` be plain data (no clocks, no state): the scan fills it, callers
//!   read it, and it is never part of the committed manifest.
//!
//! ## Limits
//!
//! - Timings are wall-clock milliseconds of this run; they are diagnostics, not
//!   a determinism claim.
//! - `Cached` counts contribution hits; `Parsed` counts collector calls (cache
//!   misses, including files whose read failed).

pub use Hosted::FactScan::Stats::Struct;
