//! # Test::Rewrite::Resource::Loader::DifferentURLIsAbsent: a loader URL whose last template chunk ends in `/dist/` is `Absent`

/// A loader URL whose last template chunk ends in `/dist/` is `Absent`.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Resource::Loader::Fn(
			&Source.replace("/out/", "/dist/"),
			Rewrite::Resource::Loader::Module::Const
		)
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
