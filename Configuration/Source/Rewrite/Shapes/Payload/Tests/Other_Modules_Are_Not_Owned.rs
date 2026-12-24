//! # Rewrite::Shapes::Payload::Tests::Other_Modules_Are_Not_Owned

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Payload::Apply::Apply::Fn as Apply;


	/// A non-entry module is not owned.
	#[test]
	fn Other_Modules_Are_Not_Owned() {
		assert_eq!(
			Apply("vs/workbench/workbench.desktop.main.js", "x", false, false),
			None
		);
	}
