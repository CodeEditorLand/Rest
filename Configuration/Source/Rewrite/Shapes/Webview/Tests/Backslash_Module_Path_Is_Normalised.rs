//! # Rewrite::Shapes::Webview::Tests::Backslash_Module_Path_Is_Normalised: backslash module path is normalised

#[test]
fn Backslash_Module_Path_Is_Normalised() {
	assert!(matches!(
		Apply(
			r"Target\Microsoft\VSCode\vs\workbench\contrib\webview\browser\pre\index.html",
			Pre_Index
		),
		Some(Effect::Rewritten(_))
	));
}

use regex::Regex;

use crate::Rewrite::Shapes::Webview::{
	Apply::Apply::Fn as Apply,
	Contract::Effect::ContractEffectEnumType as Effect,
	Tests::Support::Pre_Index::Const as Pre_Index,
};
