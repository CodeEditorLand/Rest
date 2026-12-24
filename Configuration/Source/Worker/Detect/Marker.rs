//! # Worker::Detect::Marker

use std::path::Path;
use std::path::PathBuf;

use rayon::prelude::*;
use walkdir::WalkDir;

use crate::Configuration;
use crate::Worker::Info;


/// Whether a file's text carries a worker marker.
pub(crate) fn Fn(Path:&Path) -> bool {
	let Text =
		R!(Take_Ok_Or(std::fs::read_to_string(Path), Text, _, return false));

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
