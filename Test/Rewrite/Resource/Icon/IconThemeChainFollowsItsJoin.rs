use LibraryRest::Rewrite;

use crate::Support::Source::Const as Source;
use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;

/// The file-icon-theme join expression receives the marker and keeps its join.
#[test]
pub fn Fn() {
	match Rewrite::Resource::Icon::Fn(
		"result.content = cssRules.join(\"\\n\");\n",
		"vs/workbench/services/themes/browser/fileIconThemeData.js",
	) {
		Rewrite::Contract::Outcome::Enum::Rewritten(Each) => {
			assert!(Each.contains("__LAND_FILE_ICON_THEME_URL_REWRITE_V2__"));

			assert!(Each.contains("cssRules.join(\"\\n\")"));
		},

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	}
}
