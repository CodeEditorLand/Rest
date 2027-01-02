//! # Test::Exclude::Content::ContentFamilyNeedsText: a path query does not answer for a content family, while a content query finds `ChromiumIPC` from `ipcRenderer`

/// A path query does not answer for a content family, while a content query
/// finds `ChromiumIPC` from `ipcRenderer`.
#[test]
pub fn Fn() {
	assert!(
		Exclude::Path::Fn("vs/platform/ipc/electron-browser/main.js")
			.iter()
			.all(|Each| Each.Kind != Exclude::Kind::ExcludeKindEnum::Content),
		"a path query must not answer for a content family"
	);

	assert!(
		Exclude::Content::Fn("const renderer = ipcRenderer;")
			.iter()
			.any(|Each| Each.Identity == "ChromiumIPC")
	);
}

use LibraryRest::Exclude;
