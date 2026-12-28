/// A `FileAccess.asBrowserUri` call naming a file-local iframe path constant
/// becomes an origin-based URL under `/Static/Application/`.
#[test]
pub fn Fn() {

	let Source = concat!(
		"const iframeModulePath = `vs/workbench/services/extensions/worker/webWorkerExtensionHostIframe.html`;\n",

		"const Descriptor = new WebWorkerDescriptor({\n",

		"\tesmModuleLocation: FileAccess.asBrowserUri(iframeModulePath),\n",

		"\tlabel: \"webWorkerExtensionHostIframe\",\n",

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

	assert!(Text.contains(concat!(
		"new URL(\"/Static/Application/vs/workbench/services/extensions/worker/",

		"webWorkerExtensionHostIframe.html\", location.origin)"
	)));

	assert!(!Text.contains("FileAccess.asBrowserUri"));
}

use LibraryRest::Rewrite;
