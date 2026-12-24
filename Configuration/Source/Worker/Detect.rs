//! # Worker::Detect: find the workers below a root
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Config>) -> Vec<Info::Struct>`: walks files below `<Root>`
//!   and describes each file whose name matches a worker convention or whose
//!   text carries a worker marker.
//! - `Named(<Path>) -> bool`: whether the file name ends with one of the worker
//!   conventions.
//! - `Marker(<Path>) -> bool`: whether the file text contains one of the worker
//!   markers.
//! - Refuses a disabled build: `Config.Enabled == false` returns an empty list
//!   (mechanism: early `match`).
//! - Refuses a directory as a worker: only `is_file` entries are collected
//!   (mechanism: `filter`).
//! - `MUST NOT` guess a dependency from a non-import: only `import ... from
//!   "..."` and `importScripts("...")` lines contribute (mechanism: line prefix
//!   match in `Imports`).
//!
//! ## Limits
//!
//! - Does not parse JavaScript; a multi-line import, a re-export or a dynamic
//!   `import()` is not recorded as a dependency.
//! - A file that cannot be read is treated as having no marker and no
//!   dependencies rather than failing the scan.
//! - The convention and marker lists are literal; a new convention is a code
//!   change here.

use std::path::Path;
use std::path::PathBuf;

use rayon::prelude::*;
use walkdir::WalkDir;

use crate::Configuration;
use crate::Worker::Info;
use crate::Worker::Detect::Named::Fn as Named;
use crate::Worker::Detect::Marker::Fn as Marker;
use crate::Worker::Detect::Describe::Fn as Describe;

pub mod Named;

pub mod Marker;

pub mod Describe;

pub mod Imports;


/// Every worker below the root, with the facts a compile needs.
pub fn Fn(
	Root:&Path,

	Config:&Configuration::Stage::Worker::Struct,
) -> Vec<Info::Struct> {
	match Config.Enabled {
		false => {
			return Vec::new();
		},

		true => {},
	}

	// Collect the file list first, then test and describe each file on the
	// pool: a worker marker and its imports are one file read each, and the
	// answer keeps the walk order.

	{
		let Eliminated:Vec<PathBuf> = WalkDir::new(Root)
			.follow_links(true)
			.into_iter()
			.filter_map(|Each| Each.ok())
			.filter(|Each| Each.path().is_file())
			.map(|Each| Each.path().to_path_buf())
			.collect();

		Eliminated
	}
	.par_iter()
	.filter_map(|Path:&PathBuf| {
		match Named(Path) || Marker(Path) {
			true => Some(Describe(Path, Config)),

			false => None,
		}
	})
	.collect()
}
