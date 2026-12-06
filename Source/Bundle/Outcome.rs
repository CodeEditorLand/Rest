//! # Bundle::Outcome: what a bundle produced
//!
//! ## What this is
//!
//! The output path, the source map path when one was produced, the files
//! that were written, and a digest of the entry list.
//!
//! ## Why it exists
//!
//! A bundle is an artefact, and the caller needs to know exactly which
//! files it may ship. Naming the four facts here keeps the builder's return
//! value from being a tuple a caller has to remember the order of.
//!
//! ## What it refuses
//!
//! - A claimed map: `SourceMapPath` is `Some` only when the mode produced
//!   one.
//! - A directory as an artefact: `BundledFiles` lists files, and a
//!   single-file build lists each one it wrote.
//! - A timestamp as identity: `Hash` is a digest of the entries.

/// The result of a bundling operation.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The bundle's output path, or its directory for a multi-file build.
	pub OutputPath:String,

	/// The source map path, when one was produced.
	pub SourceMapPath:Option<String>,

	/// The files that were written.
	pub BundledFiles:Vec<String>,

	/// A digest of the entry list, for cache invalidation.
	pub Hash:String,
}
