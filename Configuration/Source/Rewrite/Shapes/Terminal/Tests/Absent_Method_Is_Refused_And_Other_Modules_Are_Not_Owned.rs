//! # Rewrite::Shapes::Terminal::Tests::Absent_Method_Is_Refused_And_Other_Modules_Are_Not_Owned: a missing method is refused; another module is not owned

/// A missing method is refused; another module is not owned.
#[test]
fn Absent_Method_Is_Refused_And_Other_Modules_Are_Not_Owned() {
	assert!(matches!(
		Apply(
			"vs/workbench/contrib/terminal/electron-browser/localTerminalBackend.js",
			"class A {}\n"
		),
		Some(Effect::Refused(_))
	));

	assert_eq!(Apply("vs/other.js", "x"), None);
}

use crate::Rewrite::Shapes::Terminal::{
	Apply::Fn as Apply,
	Effect::TerminalEffectEnum as Effect,
};
