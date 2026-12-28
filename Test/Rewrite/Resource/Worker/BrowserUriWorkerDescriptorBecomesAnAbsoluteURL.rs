/// A `FileAccess.asBrowserUri` worker descriptor becomes an origin-based URL
/// under `/Static/Application/`.
#[test]
pub fn Fn() {

	let Source = concat!(
		"const Descriptor = new WebWorkerDescriptor({\n",

		"\tesmModuleLocation: () => FileAccess.asBrowserUri(\"vs/workbench/api/worker/extensionHostWorkerMain.js\"),\n",

		"\tlabel: \"extensionHostWorker\",\n",

		"});\n",
	);

	let Text = match Rewrite::Resource::Worker::Fn(
		Source,

		"vs/workbench/services/extensions/browser/webWorkerExtensionHost.js",
	)
	.expect("the module parses")

	{
		Rewrite::Contract::Outcome::Enum::Rewritten(Each) => Each,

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
