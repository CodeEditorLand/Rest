//! # Test::Rewrite::Program::Checkpoint::CheckpointAmbiguousAnchorIsReported: a repeated checkpoint anchor is reported as `Ambiguous` with its shape and count

/// A repeated checkpoint anchor is reported as `Ambiguous` with its shape and
/// count.
#[test]
pub fn Fn() {
	assert_eq!(
		Rewrite::Shapes::Program::Fn(
			concat!(
				"const a = new \
				 ElectronIPCMainProcessService(this.configuration.windowId);\n",
				"const b = new \
				 NativeWorkbenchEnvironmentService(this.configuration, \
				 productService);\n",
				"const c = new \
				 SharedProcessService(this.configuration.windowId, \
				 logService);\n",
				"const d = new FileService(logService);\n",

				"const e = new FileService(logService);\n",

				"const [{ configurationService, agentsModeService }, \
				 storageService] = await Promise.all([]);\n",
				"const workbench = new Workbench();\n",
			),

			Rewrite::Shapes::Program::Marker::Checkpoint_Marker::Const,

			Rewrite::Shapes::Program::Checkpoint::Checkpoint::Fn()
		),

		Rewrite::Shapes::Program::Contract::Outcome::ContractOutcomeEnumType::Ambiguous(
			"new FileService(...)".to_string(),

			2
		)
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
