//! # Fact::Scan::Cache::Version: the collector version every key carries
//!
//! ## Contract
//!
//! - `Fn() -> String`: delegates to `Hosted::FactScan::Version::Fn` with Rest's
//!   `Collector_Version` and package version, producing
//!   `<Collector_Version>|<Rest package version>|<executable size>:<executable
//!   mtime nanos>`.
//! - `MUST` include the running executable's size and modification time so a
//!   rebuilt `Rest` binary (any collector, parser or facade change compiled
//!   into it) automatically stops matching records written by an older build.
//! - The explicit `Collector_Version` stays as the lever for changes that do
//!   not rebuild the binary (for example a changed cache layout or an
//!   externally supplied config).
//!
//! ## Limits
//!
//! - A binary copied with its modification time and size preserved keeps the
//!   same stamp; bump `Collector_Version` in that case.
//! - When the executable metadata cannot be read the stamp is `unknown`; the
//!   explicit `Collector_Version` and package version still apply.
//! - Debug and release binaries have different stamps, so alternating builds
//!   keep two record generations; the bounded prune (when `Max_Bytes > 0`)
//!   evicts the generation whose envelope `Version` differs from the current
//!   configuration `Version` before applying its byte budget.

/// The collector version, package version and running executable stamp.
pub fn Fn() -> String {
	Hosted::FactScan::Version::Fn(
		super::Collector_Version,
		env!("CARGO_PKG_VERSION"),
	)
}
