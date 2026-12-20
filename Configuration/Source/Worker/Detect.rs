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

use std::path::{Path, PathBuf};

use rayon::prelude::*;

use walkdir::WalkDir;

use crate::{Configuration, Worker::Info};

/// Every worker below the root, with the facts a compile needs.
pub fn Fn(
	Root:&Path,

	Config:&Configuration::Worker::Struct,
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

/// Whether a file name matches a worker convention.
fn Named(Path:&Path) -> bool {

	let Name = R!(Path |> Name |> Or(""));

	let Conventions = [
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
	];

	for Each in Conventions {
		match Name.ends_with(Each) {
			true => {
				return true;
			},

			false => {},
		}
	}

	false
}

/// Whether a file's text carries a worker marker.
fn Marker(Path:&Path) -> bool {

	let Text =
		R!(Take_Ok_Or(std::fs::read_to_string(Path), Text, _, return false));

	let Markers = [
		"new Worker(",

		"new SharedWorker(",

		"self.onmessage",

		"self.postMessage",

		"importScripts(",

		"// @worker",

		"//worker",
	];

	for Each in Markers {
		match Text.contains(Each) {
			true => {
				return true;
			},

			false => {},
		}
	}

	false
}

/// The facts one worker file carries.
fn Describe(Path:&Path, Config:&Configuration::Worker::Struct) -> Info::Struct {

	let Name = R!(Path |> Name |> Or(""));

	let Shared = Name.contains("SharedWorker") || Name.contains("shared");

	let Kind = match Shared {
		true => crate::Worker::Kind::Enum::Classic,

		false => Config.Kind,
	};

	let mut Info = Info::Struct::Fn(Path.to_string_lossy().as_ref(), Kind);

	Info.Name = Info.Name.replace(".worker", "").replace("-worker", "");

	Info.Shared = Shared;

	Info.OutputPath = R!(Path::new(&Config.OutputDir)
		.join(format!("{}.js", Info.Name))
		|> Lossy);

	Info.Dependencies = Imports(Path);

	Info
}

/// The dependencies one worker names.
fn Imports(Path:&Path) -> Vec<String> {

	let Text = R!(Take_Ok_Or(
		std::fs::read_to_string(Path),

		Text,

		_,

		return Vec::new()
	));

	let mut Dependencies = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		match Trimmed.starts_with("import ") {
			true => {
				match Trimmed.find("from") {
					Some(At) => {
						let Rest = &Trimmed[At + 4..];

						match Rest.find('"') {
							Some(Open) => {
								match Rest[Open + 1..].find('"') {
									Some(Close) => {
										Dependencies.push(
											Rest[Open + 1..Open + 1 + Close]
												.to_string(),
										);
									},

									None => {},
								}
							},

							None => {},
						}
					},

					None => {},
				}
			},

			false => {},
		}

		match Trimmed.starts_with("importScripts(") {
			true => {
				match Trimmed.find('(') {
					Some(Open) => {
						match Trimmed[Open + 1..].find(')') {
							Some(Close) => {
								for Each in Trimmed[Open + 1..Open + 1 + Close]
									.split(',')

								{
									let Each = Each
										.trim()
										.trim_matches('"')
										.trim_matches('\'');

									match Each.is_empty() {
										true => {},

										false => {
											Dependencies.push(Each.to_string());
										},
									}
								}
							},

							None => {},
						}
					},

					None => {},
				}
			},

			false => {},
		}
	}

	Dependencies
}
