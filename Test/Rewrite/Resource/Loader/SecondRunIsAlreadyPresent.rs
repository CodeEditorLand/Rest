//! # Test::Rewrite::Resource::Loader::SecondRunIsAlreadyPresent: a second rewrite of the loader reports `AlreadyPresent`

/// A second rewrite of the loader reports `AlreadyPresent`.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Resource::Loader::Fn(
			&(match Rewrite::Resource::Loader::Fn(
				Source,

				Rewrite::Resource::Loader::Module::Const
			)
			.expect("the module parses")
			{
				Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(Each) => Each,

				Other => {
					Compositional::Panicked!(
						"expected a rewrite, got {:?}",

						Other
					);
				},
			}),

			Rewrite::Resource::Loader::Module::Const
		)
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
