//! # Test::Rewrite::Program::Boot::BootAnchorAbsentIsReported: a missing boot anchor is reported as `Absent` with its shape

/// A missing boot anchor is reported as `Absent` with its shape.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Shapes::Program::Fn(
			"result.main(configuration);\n",

			Rewrite::Shapes::Program::Marker::Boot_Marker::Const,

			Rewrite::Shapes::Program::Boot::Boot::Fn()
		),

		Rewrite::Shapes::Program::Contract::Outcome::ContractOutcomeEnumType::Absent(
			"const configuration = await resolveWindowConfiguration(...)"
				.to_string()
		)
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
