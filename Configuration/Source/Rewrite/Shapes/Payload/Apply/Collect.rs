//! # Rewrite::Shapes::Payload::Apply::Collect: walk `Dir` collecting every `.css` and `.html` file

/// Walk `Dir` collecting every `.css` and `.html` file.
pub(crate) fn Fn(Dir: &Path, Out: &mut Vec<PathBuf>) {
	let Options = Hosted::Scan::Options::ScanOptionsRow {
		Extensions: &[],

		Suffixes: &[".css", ".html"],

		Skip_Directories: &[],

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

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Live::Entries::Fn as Entries,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
