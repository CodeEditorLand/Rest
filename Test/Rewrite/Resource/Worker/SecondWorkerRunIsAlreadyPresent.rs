/// A second worker rewrite reports `AlreadyPresent`.
#[test]
pub fn Fn() {
	let First = match Rewrite::Resource::Worker::Fn(Worker, WorkerModule)
		.expect("the module parses")
	{
		Rewrite::Contract::Outcome::Enum::Rewritten(Each) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert_eq!(
		Rewrite::Resource::Worker::Fn(&First, WorkerModule).expect("the module parses"),
		Rewrite::Contract::Outcome::Enum::AlreadyPresent
	);
}

use LibraryRest::Rewrite;

use crate::Support::Source::Const as Source;
use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;
