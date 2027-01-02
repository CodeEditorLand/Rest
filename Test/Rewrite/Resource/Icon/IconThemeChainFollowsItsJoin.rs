//! # Test::Rewrite::Resource::Icon::IconThemeChainFollowsItsJoin: the file-icon-theme join expression receives the marker and keeps its join

/// The file-icon-theme join expression receives the marker and keeps its join.
#[test]
pub fn Fn() {
	match Rewrite::Resource::Icon::Fn(
		"static fromStorageData(storageService) {\n\
		 \tconst input = storageService.get(FileIconThemeData.STORAGE_KEY, StorageScope.PROFILE);\n\
		 \tconst data = JSON.parse(input);\n\
		 }\n\
		 result.content = cssRules.join(\"\\n\");\n",
		"vs/workbench/services/themes/browser/fileIconThemeData.js",
	) {
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(
			Each,
		) => {
			assert!(Each.contains("__LAND_FILE_ICON_THEME_URL_REWRITE_V2__"));

			assert!(
				Each.contains("__LAND_FILE_ICON_THEME_STORAGE_REBASE_V1__")
			);

			assert!(Each.contains("cssRules.join(\"\\n\")"));
		},

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	}
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
