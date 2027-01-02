//! # Test::Rewrite::Resource::Worker::BrowserUriNonWorkerPathIsAbsent: a `FileAccess.asBrowserUri` call that names no worker entry is `Absent`

/// A `FileAccess.asBrowserUri` call that names no worker entry is `Absent`.
#[test]
pub fn Fn() {
	let Source = concat!(
		"const Descriptor = FileAccess.asBrowserUri(\"vs/base/common/network.js\");\n",
	);

	assert_eq!(
		Rewrite::Resource::Worker::Fn(
			Source,
			"vs/workbench/services/extensions/browser/webWorkerExtensionHost.js",
		)
		.expect("the module parses"),
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Absent
	);
}

use LibraryRest::Rewrite;
