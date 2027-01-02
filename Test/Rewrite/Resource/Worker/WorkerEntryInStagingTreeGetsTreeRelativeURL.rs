//! # Test::Rewrite::Resource::Worker::WorkerEntryInStagingTreeGetsTreeRelativeURL: a staging-tree path is stripped at the tree root, not left in the URL

/// A staging-tree path is stripped at the tree root, not left in the URL.
#[test]
pub fn Fn() {
	let Text =
		match Rewrite::Resource::Worker::Fn("const W = new URL(\"../../../api/worker/extensionHostWorkerMain.ts?esm\", import.meta.url);\n", "/Volumes/Land/Element/Rest/Target/Microsoft/VSCode.staging/out/vs/workbench/services/extensions/browser/webWorkerExtensionHost.js").expect("the module parses") {
			Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(Each) => Each,

			Other => {
				Compositional::Panicked!("expected a rewrite, got {:?}", Other);
			},
		};

	assert!(Text.contains(
		"\"/Static/Application/vs/workbench/api/worker/extensionHostWorkerMain.js\""
	));

	assert!(!Text.contains("VSCode.staging"));
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
