//! # Configuration::Worker: the worker options
//!
//! ## What this is
//!
//! Whether worker compilation is enabled, the output directory, dependency
//! inlining, the worker kind, the bootstrap scripts and source maps.
//!
//! ## Why it exists
//!
//! `Worker::Detect` and `Worker::Bootstrap` both read the kind and the
//! output directory. One struct means a detected worker and the bootstrap
//! that wraps it cannot disagree about either.
//!
//! ## What it refuses
//!
//! - A detected-but-disabled worker: `Enabled` is read by `Detect`, which
//!   returns nothing when it is false.
//! - A per-file kind: the kind is one value for the build; a shared worker
//!   is recognised from its file name and reported per file.
//! - An implicit output directory: `OutputDir` is the only destination.

use crate::Worker::Kind;

/// The worker options.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Enable worker compilation.
	pub Enabled:bool,

	/// The directory worker bundles are written to.
	pub OutputDir:String,

	/// Inline the worker's dependencies.
	pub InlineDependencies:bool,

	/// The kind of worker generated.
	pub Kind:Kind::Enum,

	/// Scripts prepended to the worker bootstrap.
	pub BootstrapScripts:Vec<String>,

	/// Produce source maps for workers.
	pub SourceMaps:bool,
}

impl Default for Struct {
	fn default() -> Self {
		Self {
			Enabled:false,

			OutputDir:"out/workers".to_string(),

			InlineDependencies:true,

			Kind:Kind::Enum::Module,

			BootstrapScripts:Vec::new(),

			SourceMaps:true,
		}
	}
}

impl Struct {
	/// The options a worker build starts from.
	pub fn Fn() -> Self {
		Self {
			Enabled:true,
			..Default::default()
		}
	}
}
