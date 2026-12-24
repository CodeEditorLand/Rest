use LibraryRest::Rewrite;

use crate::Support::Source::Const as Source;
use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;

/// A worker entry becomes an absolute URL under `/Static/Application/`.
#[test]
pub fn Fn() {
	let Text = match Rewrite::Resource::Worker::Fn(Worker, WorkerModule)
		.expect("the module parses")
	{
		Rewrite::Contract::Outcome::Enum::Rewritten(Each) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Text.starts_with(Rewrite::Resource::Worker::Marker::Const));

	assert!(Text.contains(concat!(
		"new URL(\"/Static/Application/vs/workbench/services/extensions/\
		 browser/",
		"extensionHostWorkerMain.js\", location.origin)",
	)));
}
