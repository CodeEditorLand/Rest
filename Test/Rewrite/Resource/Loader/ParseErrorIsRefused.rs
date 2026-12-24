use LibraryRest::Rewrite;

use crate::Support::Source::Const as Source;
use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;

/// A module that does not parse is refused as `Err`.
#[test]
pub fn Fn() {
	assert!(
		Rewrite::Resource::Loader::Fn("const a = new URL(", Rewrite::Resource::Loader::Module::Const)
			.is_err()
	);
}
