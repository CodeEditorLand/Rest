//! # Test::Rewrite::Resource::Loader::BaseURLFollowsThePlacement: the loader replacement follows the supplied placement's application path

/// The loader replacement follows the supplied placement's application path.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Resource::Loader::ReplacementFor::Fn(
			&Rewrite::Contract::Placement::ContractPlacementRow {
				Application: "/App/",

				Extension: "/Ext/",

				Scheme: "vscode-file://vscode-app/",

				FileScheme: "file:///",
			}
		),
		"new URL(location.origin + \"/App/\")"
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
