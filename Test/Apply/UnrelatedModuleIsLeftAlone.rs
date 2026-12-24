/// A module no contract owns keeps its bytes and is not counted.
#[test]
pub fn Fn() {
	let Root = Root("Unrelated");

	let Path = Root.join("vs/editor/common/model.js");

	std::fs::create_dir_all(Path.parent().expect("the module has a directory"))
		.expect("the directory is creatable");

	std::fs::write(&Path, "export const Model = 1;\n")
		.expect("the module is written");

	let Report = Apply::Fn::Fn(&Root, &[]);

	assert!(Report.Written.is_empty());

	assert_eq!(Report.Unchanged, 0);

	assert!(Report.Refused.is_empty());

	assert_eq!(
		std::fs::read_to_string(&Path).expect("the module is readable"),
		"export const Model = 1;\n"
	);
}

use std::path::{Path, PathBuf};

use LibraryRest::Apply;
use LibraryRest::Substitute;

use crate::Support::Root::Fn as Root;
use crate::Support::Module::Const as Module;
use crate::Support::Selected::Fn as Selected;
use crate::Support::Write::Fn as Write;
