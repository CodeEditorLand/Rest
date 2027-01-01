//! # CLI::Run::Build::Watch::Inject::Collect: walk a directory for HTML files
//!
//! ## Contract
//!
//! - `Fn(<Dir>, <Out>)`: walks `Dir` for `.html` files, skipping build-owned
//!   asset directories (`Static`, `node_modules`, `_astro`, `Favicon`,
//!   `Isolation`).
//!
//! ## Limits
//!
//! - An unreadable directory contributes nothing.

/// Walk `Dir` for HTML files, skipping build-owned asset directories.
pub(super) fn Fn(Dir: &Path, Out: &mut Vec<PathBuf>) {
	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &["html"],

		Suffixes: &[],

		Skip_Directories: &[
			"Static",
			"node_modules",
			"_astro",
			"Favicon",
			"Isolation",
		],

		Skip_Directory_Prefix: &[],

		Skip_File: None,

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: true,

		Refuse_Errors: false,
	};

	Out.extend(Hosted::Scan::Files::Fn(Dir, &Options));
}

use std::path::{Path, PathBuf};
