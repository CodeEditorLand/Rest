//! # Worker::Info::Fn: a worker for the given source and kind

impl WorkerInfo {
	/// A worker for the given source and kind.
	pub fn Fn(
		SourcePath: impl Into<String>,

		Kind: Kind::WorkerKindEnum,
	) -> Self {
		let SourcePath = SourcePath.into();

		let Name = std::path::Path::new(&SourcePath)
			.file_stem()
			.and_then(|Each| Each.to_str())
			.unwrap_or("worker")
			.to_string();

		Self {
			Dependencies: Vec::new(),

			Kind,

			Name,

			OutputPath: SourcePath.clone(),

			Shared: false,

			SourcePath,
		}
	}
}

use crate::Worker::Kind;
use super::WorkerInfo;
