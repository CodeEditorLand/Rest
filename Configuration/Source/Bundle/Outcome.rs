//! # Bundle::Outcome: what a bundle produced
//!
//! ## Contract
//!
//! - `BundleOutcomeRow`: the bundle result (`OutputPath`, `SourceMapPath`,
//!   `BundledFiles`, `Hash`).
//! - `MUST` set `SourceMapPath` to `Some` only when the build produced a map.
//! - `MUST` list files in `BundledFiles`, never a directory.
//!
//! ## Limits
//!
//! - `Hash` is a digest of the entry list for cache invalidation, not a
//!   timestamp or a content digest of the output; the Rolldown fallback leaves
//!   it empty.

/// The result of a bundling operation.
#[derive(Debug, Clone)]
pub struct BundleOutcomeRow {

	/// The bundle's output path, or its directory for a multi-file build.
	pub OutputPath: String,

	/// The source map path, when one was produced.
	pub SourceMapPath: Option<String>,

	/// The files that were written.
	pub BundledFiles: Vec<String>,

	/// A digest of the entry list, for cache invalidation.
	pub Hash: String,
}
