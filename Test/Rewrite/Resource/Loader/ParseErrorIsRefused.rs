//! # Test::Rewrite::Resource::Loader::ParseErrorIsRefused: a module that does not parse is refused as `Err`

/// A module that does not parse is refused as `Err`.
#[test]
pub fn Fn() {
	assert!(
		Rewrite::Resource::Loader::Fn(
			"const a = new URL(",
			Rewrite::Resource::Loader::Module::Const
		)
		.is_err()
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
