//! # Rewrite::Shapes::Payload::Tests::Other_Modules_Are_Not_Owned: a non-entry module is not owned

/// A non-entry module is not owned.
#[test]
fn Other_Modules_Are_Not_Owned() {
	assert_eq!(
		Apply("vs/workbench/workbench.desktop.main.js", "x", false, false),
		None
	);
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Apply::Apply::Fn as Apply,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
