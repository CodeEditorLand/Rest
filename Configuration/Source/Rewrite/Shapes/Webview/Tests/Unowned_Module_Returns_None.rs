//! # Rewrite::Shapes::Webview::Tests::Unowned_Module_Returns_None

use regex::Regex;
use crate::Rewrite::Shapes::Webview::Apply::Apply::Fn as Apply;
use crate::Rewrite::Shapes::Webview::Tests::Support::Pre_Index::Const as Pre_Index;


	#[test]
	fn Unowned_Module_Returns_None() {
		assert_eq!(
			Apply("vs/workbench/contrib/other/file.js", Pre_Index),
			None
		);

		assert_eq!(
			Apply(
				"vs/workbench/contrib/webview/browser/pre/index.html.bak",
				Pre_Index
			),
			None
		);
	}
