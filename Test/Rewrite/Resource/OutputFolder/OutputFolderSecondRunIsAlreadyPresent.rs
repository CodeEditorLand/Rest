use LibraryRest::Rewrite;

use crate::Support::Source::Const as Source;
use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;

/// A second output-folder rewrite reports `AlreadyPresent`.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Resource::OutputFolder::Fn(
			&(match Rewrite::Resource::OutputFolder::Fn(".then(() => undefined);\n") {
				Rewrite::Contract::Outcome::Enum::Rewritten(Each) => Each,

				Other => {
					Compositional::Panicked!(
						"expected a rewrite, got {:?}",
						Other
					);
				},
			})
		),
		Rewrite::Contract::Outcome::Enum::AlreadyPresent
	);
}
