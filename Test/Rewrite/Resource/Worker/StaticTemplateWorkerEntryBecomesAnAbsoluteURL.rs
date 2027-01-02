//! # Test::Rewrite::Resource::Worker::StaticTemplateWorkerEntryBecomesAnAbsoluteURL: a static template-literal URL naming a worker entry is rewritten too

/// A static template-literal URL naming a worker entry is rewritten too.
#[test]
pub fn Fn() {
	let Text =
		match Rewrite::Resource::Worker::Fn("const W = new URL(`../worker/webWorkerExtensionHostIframe.html`, import.meta.url);\n", "vs/workbench/services/extensions/browser/webWorkerExtensionHost.js").expect("the module parses") {
			Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(Each) => Each,

			Other => {
				Compositional::Panicked!("expected a rewrite, got {:?}", Other);
			},
		};

	assert!(Text.contains(concat!(
		"\"/Static/Application/vs/workbench/services/extensions/worker/",
		"webWorkerExtensionHostIframe.html\""
	)));

	assert!(Text.contains("location.origin"));
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
