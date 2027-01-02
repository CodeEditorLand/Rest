//! # Test::Rewrite::Resource::OutputFolder::OutputFolderSecondRunIsAlreadyPresent: a second output-folder rewrite reports `AlreadyPresent`

/// A second output-folder rewrite reports `AlreadyPresent`.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Resource::OutputFolder::Fn(
			&(match Rewrite::Resource::OutputFolder::Fn(
				".then(() => undefined);\n"
			) {
				Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(Each) => Each,

				Other => {
					Compositional::Panicked!(
						"expected a rewrite, got {:?}",

						Other
					);
				},
			})
		),

		Rewrite::Contract::Outcome::ContractOutcomeEnumType::AlreadyPresent
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
