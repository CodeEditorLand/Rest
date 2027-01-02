//! # Substitute::Install::Tests::Write: write one fixture module

/// Write one fixture module.
pub(crate) fn Fn(Root: &Path, Module: &str, Text: &str) {
	let Path = Root.join(Module);

	std::fs::create_dir_all(Path.parent().expect("parent")).expect("mkdir");

	std::fs::write(&Path, Text).expect("write");
}

use std::path::{Path, PathBuf};

use crate::Substitute::{Contract, Materialize, Type};
