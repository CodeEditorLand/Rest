//! # Test::Rewrite::Resource::OutputFolder::OutputFolderAnchorAbsentIsReported: a promise chain with another `.then` anchor is `Absent`

/// A promise chain with another `.then` anchor is `Absent`.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Resource::OutputFolder::Fn(".then(function () {});\n"),
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Absent
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
