//! # Rewrite::Shapes::Webview::Tests::Backslash_Module_Path_Is_Normalised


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
use crate::Rewrite::Shapes::Webview::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Webview::Apply::Apply::Fn as Apply;
use crate::Rewrite::Shapes::Webview::Tests::Support::Pre_Index::Const as Pre_Index;
