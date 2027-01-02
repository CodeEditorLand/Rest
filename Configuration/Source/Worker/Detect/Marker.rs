//! # Worker::Detect::Marker: whether a file's text carries a worker marker

/// Whether a file's text carries a worker marker.
pub(crate) fn Fn(Path: &Path) -> bool {
	let Text =
		R!(Take_Ok_Or(Hosted::Scan::File::Text(Path), Text, _, return false));

	for Each in [
		"new Worker(",
		"new SharedWorker(",
		"self.onmessage",
		"self.postMessage",
		"importScripts(",
		"// @worker",
		"//worker",
	] {
		match Text.contains(Each) {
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
