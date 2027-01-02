//! # Test::Rewrite::Resource::Worker::WorkerEntryBecomesAnAbsoluteURL: a worker entry becomes an absolute URL under `/Static/Application/`

/// A worker entry becomes an absolute URL under `/Static/Application/`.
#[test]
pub fn Fn() {
	let Text = match Rewrite::Resource::Worker::Fn(Worker, WorkerModule)
		.expect("the module parses")
	{
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(
			Each,
		) => Each,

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

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
