/// A missing enablement method is reported as `Absent` with its shape.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Shapes::Program::Fn(
			"export class A {\n	store(key, value) {\n	}\n}\n",
			Rewrite::Shapes::Program::Marker::Enablement_Marker::Const,
			Rewrite::Shapes::Program::Enablement::Enablement::Fn()
		),
		Rewrite::Shapes::Program::Contract::Outcome::Enum::Absent("the method remove(...)".to_string())
	);
}

use LibraryRest::Rewrite;

use crate::Support::Source::Const as Source;
use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;
