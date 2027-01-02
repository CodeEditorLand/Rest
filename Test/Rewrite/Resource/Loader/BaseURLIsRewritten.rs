//! # Test::Rewrite::Resource::Loader::BaseURLIsRewritten: the loader base URL is rewritten to the application origin with the marker

/// The loader base URL is rewritten to the application origin with the marker.
#[test]
pub fn Fn() {
	let Text = match Rewrite::Resource::Loader::Fn(
		Source,
		Rewrite::Resource::Loader::Module::Const,
	)
	.expect("the module parses")
	{
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(
			Each,
		) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Text.starts_with(Rewrite::Resource::Loader::Marker::Const));

	assert!(Text.contains(
		"const baseUrl = new URL(location.origin + \"/Static/Application/\");"
	));

	assert!(!Text.contains("vscode-file"));
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
