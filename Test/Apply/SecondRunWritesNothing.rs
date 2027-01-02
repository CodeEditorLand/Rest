//! # Test::Apply::SecondRunWritesNothing: a second application over the same tree writes nothing and reports one unchanged module

/// A second application over the same tree writes nothing and reports one
/// unchanged module.
#[test]
pub fn Fn() {
	let Root = Root("Second");

	Write(&Root, "export class ElectronIPCMainProcessService {}\n");

	Apply::Fn::Fn(&Root, &Selected());

	let Report = Apply::Fn::Fn(&Root, &Selected());

	assert!(Report.Written.is_empty());

	assert_eq!(Report.Unchanged, 1);

	assert!(Report.Refused.is_empty());
}

use std::path::{Path, PathBuf};

use LibraryRest::{Apply, Substitute};

use crate::Support::{
	Module::Const as Module,
	Root::Fn as Root,
	Selected::Fn as Selected,
	Write::Fn as Write,
};
