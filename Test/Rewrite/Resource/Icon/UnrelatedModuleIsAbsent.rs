/// An unowned module is `Absent`.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Resource::Icon::Fn("const a = 1;\n", "vs/editor/common/model.js"),
		Rewrite::Contract::Outcome::Enum::Absent
	);
}

use LibraryRest::Rewrite;

use crate::Support::Source::Const as Source;
use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;
