//! # Test::Rewrite::Resource::Loader::MissingConstructionIsAbsent: a module with no loader construction is `Absent`

/// A module with no loader construction is `Absent`.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Resource::Loader::Fn(
			"const a = 1;\n",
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
