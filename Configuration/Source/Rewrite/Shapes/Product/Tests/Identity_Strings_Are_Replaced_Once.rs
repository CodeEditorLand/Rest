//! # Rewrite::Shapes::Product::Tests::Identity_Strings_Are_Replaced_Once: identity strings are replaced once and a second pass is `None`

/// Identity strings are replaced once and a second pass is `None`.
#[test]
fn Identity_Strings_Are_Replaced_Once() {
	let Out = Apply("const a = \"Code - OSS\"; const b = \"code-oss\"; const c = \".vscode-oss\";").expect("changed");

	assert!(Out.contains("FIDDEE"));

	assert!(Out.contains("fiddee"));

	assert!(Out.contains(".fiddee"));

	assert!(!Out.contains("Code - OSS"));

	assert_eq!(Apply(&Out), None);
}

use crate::Rewrite::Shapes::Product::Apply::Fn as Apply;
