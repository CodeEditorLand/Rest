use LibraryRest::Rewrite;

use crate::Support::Source::Const as Source;
use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;

/// The output-folder promise chain gains `.catch(() => undefined)` and the
/// marker.
#[test]
pub fn Fn() {
	match Rewrite::Resource::OutputFolder::Fn(concat!(
		"this.outputFolderCreationPromise = this.fileService.createFolder(\n",
		"    this.outputLocation,\n",
		").then(() => undefined);\n",
	)) {
		Rewrite::Contract::Outcome::Enum::Rewritten(Each) => {
			assert!(Each.contains("__LAND_OUTPUT_FOLDER_CATCH__"));

			assert!(Each.contains(".catch(() => undefined)"));
		},

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	}
}
