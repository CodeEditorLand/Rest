//! # Worker::Info: one detected worker
//!
//! ## What this is
//!
//! Where a worker came from, where its output goes, its name, its kind, the
//! dependencies it named and whether it is shared.
//!
//! ## Why it exists
//!
//! Detection answers with these facts and the compile pass consumes them.
//! Naming the shape means detection never has to return a tuple and a
//! caller never has to re-derive the name from the path.
//!
//! ## What it refuses
//!
//! - A missing name: it is derived from the file stem, and `worker` is the
//!   stated fallback.
//! - A shared flag without a kind: `Shared` is a fact about the file, and
//!   the kind stays what the caller asked for.
//! - A borrowed path: every field is owned.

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
			OutputPath:SourcePath.clone(),

			SourcePath,

			Name,

			Kind,

			Dependencies:Vec::new(),

			Shared:false,
		}
	}
}
