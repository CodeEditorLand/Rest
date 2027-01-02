//! # Test::Substitute::Install::GalleryProviderFallsBackToMountain: the Mountain-backed gallery provider enables itself from the Land host invoke and reads README/CHANGELOG through Mountain's `extensionGallery:*` routes

/// The Mountain-backed gallery provider enables itself from the Land host
/// invoke, reads README/CHANGELOG through Mountain's `extensionGallery:*`
/// routes when the product names no resource template, and derives its
/// details link from the product/generated gallery instead of a URL literal.
#[test]
pub fn Fn() {
	let Root = Scratch::Dir::Fn("rest-gallery-provider-fallback", "tree");

	Write(
		&Root,
		"vs/platform/telemetry/common/telemetryService.js",
		"export class TelemetryService {}\n",
	);

	Write(
		&Root,
		"vs/platform/extensionManagement/common/extensionGalleryService.js",
		"export class AbstractExtensionGalleryService {}\n",
	);

	Write(
		&Root,
		"vs/workbench/services/update/electron-browser/updateService.js",
		"// upstream desktop update service\n",
	);

	let Installed = Substitute::Install::Fn(&Root, false);

	assert!(Installed.Refused.is_empty(), "{:?}", Installed.Refused);

	let mut Gallery =
		std::fs::read_to_string(Root.join(
			"vs/platform/extensionManagement/common/CELGalleryService.js",
		))
		.expect("the gallery provider is written");

	let mut Pending = vec![Root.join(
		"vs/platform/extensionManagement/common/ExtensionGalleryService",
	)];

	while let Some(Directory) = Pending.pop() {
		for Entry in std::fs::read_dir(&Directory)
			.expect("the gallery leaf directory is readable")
		{
			let Entry = Entry.expect("the gallery leaf entry is readable");

			let Path = Entry.path();

			if Path.is_dir() {
				Pending.push(Path);
				continue;
			}

			if Path.extension().and_then(|Each| Each.to_str()) == Some("js") {
				Gallery.push_str(
					&std::fs::read_to_string(&Path).expect("the gallery leaf is readable"),
				);
			}
		}
	}

	assert!(
		Gallery.contains("extensionGallery:getReadme"),
		"README falls back to Mountain's gallery asset route"
	);

	assert!(
		Gallery.contains("extensionGallery:getChangelog"),
		"CHANGELOG falls back to Mountain's gallery asset route"
	);

	assert!(
		Gallery.contains("typeof FindInvoke() === \"function\""),
		"isEnabled accepts the Mountain host invoke as gallery availability"
	);

	assert!(
		Gallery.contains("__LAND_EXTENSIONS_GALLERY__"),
		"detailsLink reads the build-generated gallery object when the product has no itemUrl"
	);

	assert!(
		Gallery.contains("vscode:extension/"),
		"detailsLink falls back to the editor's extension URI without inventing a registry URL"
	);

	assert!(
		!Gallery.contains("open-vsx.org"),
		"the gallery provider carries no registry URL literal"
	);

	assert!(
		!Gallery.contains("Gallery.serviceUrl || Gallery.itemUrl"),
		"isEnabled no longer requires a product.json extensionsGallery object"
	);

	Scratch::Clean::Fn(&Root);
}

use LibraryRest::Substitute;
use TestSupport::Scratch;

use crate::Support::Write::Fn as Write;
