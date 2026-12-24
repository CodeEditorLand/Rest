use LibraryRest::Rewrite;

use crate::Support::Source::Const as Source;
use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;

/// The loader base URL is rewritten to the application origin with the marker.
#[test]
pub fn Fn() {
	let Text = match Rewrite::Resource::Loader::Fn(Source, Rewrite::Resource::Loader::Module::Const)
		.expect("the module parses")
	{
		Rewrite::Contract::Outcome::Enum::Rewritten(Each) => Each,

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
