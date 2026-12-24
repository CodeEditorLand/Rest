use LibraryRest::Rewrite;

use crate::Support::Source::Const as Source;
use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;

/// A promise chain with another `.then` anchor is `Absent`.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Resource::OutputFolder::Fn(".then(function () {});\n"),
		Rewrite::Contract::Outcome::Enum::Absent
	);
}
