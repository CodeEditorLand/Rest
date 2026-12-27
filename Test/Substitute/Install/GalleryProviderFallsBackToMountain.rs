/// The Mountain-backed gallery provider enables itself from the Land host
/// invoke, reads README/CHANGELOG through Mountain's `extensionGallery:*`
/// routes when the product names no resource template, and falls back to the
/// Open VSX extension page for its details link.
#[test]
pub fn Fn() {
	let Root = std::env::temp_dir()
		.join(format!("rest-gallery-provider-fallback-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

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

	let Gallery =
		std::fs::read_to_string(Root.join(
			"vs/platform/extensionManagement/common/CELGalleryService.js",
		))
		.expect("the gallery provider is written");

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
		Gallery.contains("https://open-vsx.org/extension/{publisher}/{name}"),
		"detailsLink falls back to the Open VSX extension page"
	);

	assert!(
		!Gallery.contains("Gallery.serviceUrl || Gallery.itemUrl"),
		"isEnabled no longer requires a product.json extensionsGallery object"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryRest::Substitute;

use crate::Support::Write::Fn as Write;
