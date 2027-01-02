//! # Test::Rewrite::Resource::Worker::SecondWorkerRunIsAlreadyPresent: a second worker rewrite reports `AlreadyPresent`

/// A second worker rewrite reports `AlreadyPresent`.
#[test]
pub fn Fn() {
	let First = match Rewrite::Resource::Worker::Fn(Worker, WorkerModule)
		.expect("the module parses")
	{
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(
			Each,
		) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert_eq!(
		Rewrite::Resource::Worker::Fn(&First, WorkerModule)
			.expect("the module parses"),
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::AlreadyPresent
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
