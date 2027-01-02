//! # Test::Exclude::Path::WorkerHostStaysShipped: the upstream browser worker extension host is product code, not an exclusion: no family owns its modules and the `ExtensionHostWorker` flavour uses the upstream entry

/// The upstream browser worker extension host is product code, not an
/// exclusion: no family owns its modules, and the `ExtensionHostWorker`
/// flavour still starts from the upstream worker entry.
#[test]
pub fn Fn() {
	for Module in [
		"vs/workbench/api/worker/extensionHostWorker.js",
		"vs/workbench/api/worker/extensionHostWorkerMain.js",
		"vs/workbench/api/worker/extHost.worker.services.js",
		"vs/workbench/api/worker/extHostConsoleForwarder.js",
		"vs/workbench/api/worker/extHostExtensionService.js",
		"vs/workbench/services/extensions/browser/webWorkerExtensionHost.js",
		"vs/workbench/services/extensions/browser/webWorkerFileSystemProvider.js",
		"vs/workbench/services/extensions/worker/polyfillNestedWorker.js",
		"vs/workbench/services/extensions/worker/webWorkerExtensionHostIframe.html",
	] {
		let Owners = Exclude::Path::Fn(Module);

		assert!(
			Owners.is_empty(),
			"{Module} must not be owned by an exclusion family: {:?}",
			Owners.iter().map(|Each| Each.Identity).collect::<Vec<_>>()
		);
	}

	assert!(
		!Exclude::Family::Fn().iter().any(|Each| Each.Identity == "WebWorker"),
		"the stale WebWorker exclusion family must stay removed"
	);

	assert!(
		LibraryRest::Flavor::RestFlavor::ExtensionHostWorker
			.Entries()
			.contains(&"vs/workbench/api/worker/extensionHostWorker.js"),
		"the ExtensionHostWorker flavour must start from the upstream worker entry"
	);
}

use LibraryRest::Exclude;
