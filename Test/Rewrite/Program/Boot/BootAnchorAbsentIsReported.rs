/// A missing boot anchor is reported as `Absent` with its shape.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Shapes::Program::Fn(
			"result.main(configuration);\n",
			Rewrite::Shapes::Program::Marker::Boot_Marker::Const,
			Rewrite::Shapes::Program::Boot::Boot::Fn()
		),
		Rewrite::Shapes::Program::Contract::Outcome::Enum::Absent(
			"const configuration = await resolveWindowConfiguration(...)"
				.to_string()
		)
	);
}

use LibraryRest::Rewrite;

use crate::Support::Source::Const as Source;
use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;
