//! # Worker::Detect::Named: whether a file name matches a worker convention

/// Whether a file name matches a worker convention.
pub(crate) fn Fn(Path: &Path) -> bool {
	let Name = R!(Path |> Name |> Or(""));

	for Each in [
		".worker.ts",
		".worker.js",
		".worker.tsx",
		".worker.jsx",
		"-worker.ts",
		"-worker.js",
		"worker.ts",
		"worker.js",
		"SharedWorker.ts",
		"SharedWorker.js",
	] {
		match Name.ends_with(Each) {
			true => {
				return true;
			},

			false => {},
		}
	}

	false
}

use std::path::{Path, PathBuf};

use rayon::prelude::*;
use walkdir::WalkDir;

use crate::{Configuration, Worker::Info};
