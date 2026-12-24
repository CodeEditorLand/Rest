use LibraryRest::Rewrite;

use crate::Support::Source::Const as Source;
use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;

/// A module with no loader construction is `Absent`.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Resource::Loader::Fn("const a = 1;\n", Rewrite::Resource::Loader::Module::Const)
			.expect("the module parses"),
		Rewrite::Contract::Outcome::Enum::Absent
	);
}
