//! # Test::Rewrite::Resource::Worker::BrowserUriWorkerDescriptorBecomesAnAbsoluteURL: a `FileAccess.asBrowserUri` worker descriptor becomes an origin-based URL under `/Static/Application/`

/// A `FileAccess.asBrowserUri` worker descriptor becomes an origin-based URL
/// under `/Static/Application/`.
#[test]
pub fn Fn() {
	let Text = match Rewrite::Resource::Worker::Fn(
		concat!(
		"const Descriptor = new WebWorkerDescriptor({\n",

		"\tesmModuleLocation: () => FileAccess.asBrowserUri(\"vs/workbench/api/worker/extensionHostWorkerMain.js\"),\n",

		"\tlabel: \"extensionHostWorker\",\n",

		"});\n",
	),

		"vs/workbench/services/extensions/browser/webWorkerExtensionHost.js",
	)
	.expect("the module parses")

	{
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(Each) => Each,

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert!(Text.starts_with(Rewrite::Resource::Worker::Marker::Const));

	assert!(Text.contains(concat!(
		"new URL(\"/Static/Application/vs/workbench/api/worker/",
		"extensionHostWorkerMain.js\", location.origin)"
	)));

	assert!(!Text.contains("FileAccess.asBrowserUri"));
}

use LibraryRest::Rewrite;
