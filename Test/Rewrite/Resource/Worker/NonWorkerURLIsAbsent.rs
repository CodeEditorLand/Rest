use LibraryRest::Rewrite;

use crate::Support::Source::Const as Source;
use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;

/// A relative URL that names no worker entry is `Absent`.
#[test]
pub fn Fn() {
	let Other =
		Worker.replace("extensionHostWorkerMain.ts?esm", "someModule.js");

	assert_eq!(
		Rewrite::Resource::Worker::Fn(&Other, WorkerModule).expect("the module parses"),
		Rewrite::Contract::Outcome::Enum::Absent
	);
}
