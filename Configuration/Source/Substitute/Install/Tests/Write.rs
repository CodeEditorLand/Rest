//! # Substitute::Install::Tests::Write


	/// Write one fixture module.
	pub(crate) fn Fn(Root:&Path, Module:&str, Text:&str) {
		let Path = Root.join(Module);

		std::fs::create_dir_all(Path.parent().expect("parent")).expect("mkdir");

		std::fs::write(&Path, Text).expect("write");
	}

use std::path::Path;
use std::path::PathBuf;

use crate::Substitute::Contract;
use crate::Substitute::Materialize;
use crate::Substitute::Type;
