//! # Test::Rewrite::Resource::Icon::ChainFollowsThePlacement: the chain follows a supplied placement and `Witness()` matches `Chain()`

/// The chain follows a supplied placement and `Witness()` matches `Chain()`.
#[test]
pub fn Fn() {
	let Chain = Rewrite::Resource::Icon::ChainFor::Fn(
		&Rewrite::Contract::Placement::ContractPlacementRow {
			Application: "/App/",

			Extension: "/Ext/",

			FileScheme: "file:///",

			Scheme: "vscode-file://vscode-app/",
		},
	);

	// The chain escapes the separators, so the segments are matched unescaped.
	assert!(Chain.contains("App"), "{}", Chain);

	assert!(Chain.contains("Ext"), "{}", Chain);

	assert!(Chain.contains("out"), "{}", Chain);

	assert_eq!(
		Rewrite::Resource::Icon::ChainFor::Fn(&Rewrite::Contract::Witness::Fn()),
		Rewrite::Resource::Icon::Chain::Fn()
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
