//! # Test::Rewrite::Program::Checkpoint::CheckpointAnchorAbsentIsReported: a missing checkpoint anchor is reported as `Absent` with its shape

/// A missing checkpoint anchor is reported as `Absent` with its shape.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Shapes::Program::Fn(
			"const a = new \
			 ElectronIPCMainProcessService(this.configuration.windowId);\n",
			Rewrite::Shapes::Program::Marker::Checkpoint_Marker::Const,

			Rewrite::Shapes::Program::Checkpoint::Checkpoint::Fn()
		),

		Rewrite::Shapes::Program::Contract::Outcome::ContractOutcomeEnumType::Absent(
			"new NativeWorkbenchEnvironmentService(...)".to_string()
		)
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
