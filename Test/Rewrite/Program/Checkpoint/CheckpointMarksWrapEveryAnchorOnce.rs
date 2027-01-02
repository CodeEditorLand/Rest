//! # Test::Rewrite::Program::Checkpoint::CheckpointMarksWrapEveryAnchorOnce: each checkpoint anchor receives its marker once and a second run is `AlreadyPresent`

/// Each checkpoint anchor receives its marker once and a second run is
/// `AlreadyPresent`.
#[test]
pub fn Fn() {
	let Out = match Rewrite::Shapes::Program::Fn(
		concat!(
			"const a = new \
			 ElectronIPCMainProcessService(this.configuration.windowId);\n",
			"const b = new \
			 NativeWorkbenchEnvironmentService(this.configuration, \
			 productService);\n",
			"const c = new SharedProcessService(this.configuration.windowId, \
			 logService);\n",
			"const d = new FileService(logService);\n",

			"const [{ configurationService, agentsModeService }, \
			 storageService] = await Promise.all([]);\n",
			"const workbench = new Workbench();\n",
		),

		Rewrite::Shapes::Program::Marker::Checkpoint_Marker::Const,

		Rewrite::Shapes::Program::Checkpoint::Checkpoint::Fn(),
	) {
		Rewrite::Shapes::Program::Contract::Outcome::ContractOutcomeEnumType::Rewritten(Each) => {
			Each
		},

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Out.contains("land:desktop:CP1:MainProcessService"));

	assert!(Out.contains("land:desktop:CP6:Workbench"));

	assert_eq!(
		Rewrite::Shapes::Program::Fn(
			&Out,

			Rewrite::Shapes::Program::Marker::Checkpoint_Marker::Const,

			Rewrite::Shapes::Program::Checkpoint::Checkpoint::Fn()
		),

		Rewrite::Shapes::Program::Contract::Outcome::ContractOutcomeEnumType::AlreadyPresent
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
