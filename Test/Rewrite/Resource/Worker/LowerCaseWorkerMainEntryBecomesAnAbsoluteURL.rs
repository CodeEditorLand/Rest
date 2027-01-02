//! # Test::Rewrite::Resource::Worker::LowerCaseWorkerMainEntryBecomesAnAbsoluteURL: a lowercase `workerMain` entry is recognised by both the `new URL` and the `FileAccess.asBrowserUri` rewrites

/// A lowercase `workerMain` entry is recognised by both the `new URL` and the
/// `FileAccess.asBrowserUri` rewrites.
#[test]
pub fn Fn() {
	let Text = match Rewrite::Resource::Worker::Fn(
		concat!(
		"const Bundler = new URL(\"../../../api/worker/textMateTokenizationWorker.workerMain.ts?esm\", import.meta.url);\n",

		"const Descriptor = FileAccess.asBrowserUri(\"vs/workbench/services/textMate/browser/backgroundTokenization/worker/textMateTokenizationWorker.workerMain.js\");\n",
	),

		"vs/workbench/services/textMate/browser/backgroundTokenization/threadedBackgroundTokenizerFactory.js",
	)
	.expect("the module parses")

	{
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(Each) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	let Expected = concat!(
		"\"/Static/Application/vs/workbench/services/textMate/browser/backgroundTokenization/worker/",
		"textMateTokenizationWorker.workerMain.js\""
	);

	assert_eq!(
		Text.matches(Expected).count(),
		2,
		"both descriptor forms resolve to the same Static/Application entry"
	);

	assert!(Text.contains("location.origin"));
}

use LibraryRest::Rewrite;
