//! # Declare::Count_Dts: count the `.d.ts` files below a directory

/// Count the `.d.ts` files below a directory.
pub(super) fn Fn(Root: &Path) -> usize {
	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &[],

		Suffixes: &[".d.ts"],

		Skip_Directories: &[],

		Skip_Directory_Prefix: &[],

		Skip_File: None,

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: true,

		Refuse_Errors: false,
	};

	Hosted::Scan::Files::Fn(Root, &Options).len()
}

use std::path::Path;
