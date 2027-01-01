//! # Prerequisite::ExtensionPoint::Index::Collect: collect TypeScript files
//!
//! ## Contract
//!
//! - `Fn(<Directory>, <Files>)`: collects every `.ts` file below a directory,
//!   excluding `.d.ts` declarations.
//!
//! ## Limits
//!
//! - An unreadable directory contributes nothing.

/// Collect the TypeScript files below a directory.
pub(crate) fn Fn(Directory: &Path, Files: &mut Vec<std::path::PathBuf>) {
	let Skip_File = |Name: &str| Name.ends_with(".d.ts");

	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &["ts"],

		Suffixes: &[],

		Skip_Directories: &[],

		Skip_Directory_Prefix: &[],

		Skip_File: Some(&Skip_File),

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: true,

		Refuse_Errors: false,
	};

	Files.extend(Hosted::Scan::Files::Fn(Directory, &Options));
}

use std::path::Path;
