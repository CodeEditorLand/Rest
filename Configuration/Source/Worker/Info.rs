//! # Worker::Info: one detected worker
//!
//! ## Contract
//!
//! - `Struct`: the source path, output path, name, kind, named dependencies and
//!   shared flag of one detected worker.
//! - `Struct::Fn(<SourcePath>, <Kind>) -> Struct`: derives `Name` from the
//!   source file stem, falls back to `"worker"`, and starts with `OutputPath ==
//!   SourcePath`, no dependencies and `Shared == false`.
//! - `MUST` fall back to `"worker"` when the file has no stem (mechanism:
//!   `unwrap_or("worker")`).
//! - `MUST` own every field (mechanism: `String`, `Kind::Enum`, `Vec<String>`,
//!   `bool`).
//!
//! ## Limits
//!
//! - Does not detect dependencies or the shared flag: `Detect` fills those
//!   after construction.
//! - Does not validate that `<SourcePath>` exists or that `<OutputPath>` is
//!   writable.

use crate::Worker::Kind;

/// One detected worker file.
#[derive(Debug, Clone)]
pub struct Struct {

	/// The path to the worker source.
	pub SourcePath:String,

	/// The path to the worker output.
	pub OutputPath:String,

	/// The worker's name, derived from its file stem.
	pub Name:String,

	/// The context the worker runs in.
	pub Kind:Kind::Enum,

	/// The dependencies the worker named.
	pub Dependencies:Vec<String>,

	/// Whether this is a shared worker.
	pub Shared:bool,
}

impl Struct {

	/// A worker for the given source and kind.
	pub fn Fn(SourcePath:impl Into<String>, Kind:Kind::Enum) -> Self {
		let SourcePath = SourcePath.into();

		let Name = std::path::Path::new(&SourcePath)
			.file_stem()
			.and_then(|Each| Each.to_str())
			.unwrap_or("worker")
			.to_string();

		Self {
			Dependencies:Vec::new(),

			Kind,

			Name,

			OutputPath:SourcePath.clone(),

			Shared:false,

			SourcePath,
		}
	}
}
