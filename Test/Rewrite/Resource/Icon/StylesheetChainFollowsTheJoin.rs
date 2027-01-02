//! # Test::Rewrite::Resource::Icon::StylesheetChainFollowsTheJoin: the stylesheet join expression receives the marker and URL chain

/// The stylesheet join expression receives the marker and URL chain.
#[test]
pub fn Fn() {
	let Text = match Rewrite::Resource::Icon::Fn(
		"function getCSS() {\n    return rules.join(\"\\n\");\n}\n",
		"vs/platform/theme/browser/iconsStyleSheet.js",
	) {
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(
			Each,
		) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Text.contains("__LAND_ICONS_STYLESHEET_URL_REWRITE_V2__"));

	assert!(Text.contains(
		".replace(/vscode-file:\\/\\/vscode-app\\/Static\\/Application\\/out\\\
		 //g,"
	));
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
