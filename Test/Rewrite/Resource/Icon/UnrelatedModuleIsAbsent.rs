//! # Test::Rewrite::Resource::Icon::UnrelatedModuleIsAbsent: an unowned module is `Absent`

/// An unowned module is `Absent`.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Resource::Icon::Fn(
			"const a = 1;\n",
			"vs/editor/common/model.js"
		),
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Absent
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
