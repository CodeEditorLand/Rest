//! # Test::Rewrite::Program::Enablement::EnablementMethodAbsentIsReported: a missing enablement method is reported as `Absent` with its shape

/// A missing enablement method is reported as `Absent` with its shape.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Shapes::Program::Fn(
			"export class A {\n	store(key, value) {\n	}\n}\n",

			Rewrite::Shapes::Program::Marker::Enablement_Marker::Const,

			Rewrite::Shapes::Program::Enablement::Enablement::Fn()
		),

		Rewrite::Shapes::Program::Contract::Outcome::ContractOutcomeEnumType::Absent(
			"the method remove(...)".to_string()
		)
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
