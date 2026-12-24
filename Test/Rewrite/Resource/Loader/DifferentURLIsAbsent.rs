/// A loader URL whose last template chunk ends in `/dist/` is `Absent`.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Resource::Loader::Fn(
			&Source.replace("/out/", "/dist/"),
			Rewrite::Resource::Loader::Module::Const
		)
		.expect("the module parses"),
		Rewrite::Contract::Outcome::Enum::Absent
	);
}

use LibraryRest::Rewrite;

use crate::Support::Source::Const as Source;
use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;
