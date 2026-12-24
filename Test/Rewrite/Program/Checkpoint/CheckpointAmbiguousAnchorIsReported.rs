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
		Rewrite::Shapes::Program::Contract::Outcome::Enum::Ambiguous(
			"new FileService(...)".to_string(),
			2
		)
	);
}

use LibraryRest::Rewrite;

use crate::Support::Source::Const as Source;
use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;
