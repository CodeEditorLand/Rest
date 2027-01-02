//! # Test::Rewrite::Resource::Worker::NonWorkerURLIsAbsent: a relative URL that names no worker entry is `Absent`

/// A relative URL that names no worker entry is `Absent`.
#[test]
pub fn Fn() {
	let Other =
		Worker.replace("extensionHostWorkerMain.ts?esm", "someModule.js");

	assert_eq!(
		Rewrite::Resource::Worker::Fn(&Other, WorkerModule)
			.expect("the module parses"),
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Absent
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
