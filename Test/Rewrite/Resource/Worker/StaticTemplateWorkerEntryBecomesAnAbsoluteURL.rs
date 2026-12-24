/// A static template-literal URL naming a worker entry is rewritten too.
#[test]
pub fn Fn() {
	let Text =
		match Rewrite::Resource::Worker::Fn("const W = new URL(`../worker/webWorkerExtensionHostIframe.html`, import.meta.url);\n", "vs/workbench/services/extensions/browser/webWorkerExtensionHost.js").expect("the module parses") {
			Rewrite::Contract::Outcome::Enum::Rewritten(Each) => Each,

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

use crate::Support::Source::Const as Source;
use crate::Support::Worker::Const as Worker;
use crate::Support::WorkerModule::Const as WorkerModule;
