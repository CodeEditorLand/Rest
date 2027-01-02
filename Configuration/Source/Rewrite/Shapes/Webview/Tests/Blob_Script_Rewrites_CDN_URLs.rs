//! # Rewrite::Shapes::Webview::Tests::Blob_Script_Rewrites_CDN_URLs: blob script rewrites CDN URLs

#[test]
fn Blob_Script_Rewrites_CDN_URLs() {
	let Rewritten = match Apply(Pre_Index_Module, Pre_Index) {
		Some(Effect::Rewritten(Text)) => Text,

		Other => panic!("expected rewrite, got {:?}", Other),
	};

	assert!(Rewritten.contains("file+\\.vscode-resource\\.vscode-cdn\\.net"));

	assert!(
		Rewritten.contains(
			"https:\\/\\/file\\+\\.vscode-resource\\.vscode-cdn\\.net"
		)
	);

	assert!(Rewritten.contains("file+.vscode-resource.vscode-cdn.net/"));
}

use crate::Rewrite::Shapes::Webview::{
	Apply::Apply::Fn as Apply,
	Contract::Effect::ContractEffectEnumType as Effect,
	Tests::Support::{
		Pre_Index::Const as Pre_Index,
		Pre_Index_Module::Const as Pre_Index_Module,
	},
};
