//! # Worker::Detect: find the workers below a root
//!
//! ## What this is
//!
//! The worker scan: every file whose name matches a worker convention or
//! whose text carries a worker marker, described as a `Info::Struct` with
//! its dependencies.
//!
//! ## Why it exists
//!
//! A worker is recognised by convention, not by a manifest. The scan is the
//! one place that knows the conventions, so the compile pass takes a list
//! instead of re-deciding what a worker is.
//!
//! ## What it refuses
//!
//! - A disabled build: `Enabled` false returns nothing.
//! - A directory as a worker: only files are considered.
//! - A dependency guessed from a non-import: only `import ... from "..."` and
//!   `importScripts("...")` lines contribute.
//!
//! Implementation detail: `Named`, `Marker` and `Imports` are the three
//! tests of one scan, used by `Fn` alone.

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
	let Files:Vec<PathBuf> = WalkDir::new(Root)
		.follow_links(true)
		.into_iter()
		.filter_map(|Each| Each.ok())
		.filter(|Each| Each.path().is_file())
		.map(|Each| Each.path().to_path_buf())
		.collect();

	Files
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
	let Name = Path.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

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
	let Text = match std::fs::read_to_string(Path) {
		Ok(Text) => Text,

		Err(_) => {
			return false;
		},
	};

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
	let Name = Path.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

	let Shared = Name.contains("SharedWorker") || Name.contains("shared");

	let Kind = match Shared {
		true => crate::Worker::Kind::Enum::Classic,

		false => Config.Kind,
	};

	let mut Info = Info::Struct::Fn(Path.to_string_lossy().as_ref(), Kind);

	Info.Name = Info.Name.replace(".worker", "").replace("-worker", "");

	Info.Shared = Shared;

	Info.OutputPath = Path::new(&Config.OutputDir)
		.join(format!("{}.js", Info.Name))
		.to_string_lossy()
		.to_string();

	Info.Dependencies = Imports(Path);

	Info
}

/// The dependencies one worker names.
fn Imports(Path:&Path) -> Vec<String> {
	let Text = match std::fs::read_to_string(Path) {
		Ok(Text) => Text,

		Err(_) => {
			return Vec::new();
		},
	};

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
