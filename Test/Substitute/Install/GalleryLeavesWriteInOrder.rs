//! # Test::Substitute::Install::GalleryLeavesWriteInOrder: the gallery leaf table installs every leaf in sorted relative-path order and writes each once

/// The gallery leaf table installs every leaf in sorted relative-path order
/// and writes each leaf once.
#[test]
pub fn Fn() {
	let Root = Scratch::Dir::Fn("rest-gallery-leaves-order", "tree");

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

	Write(
		&Root,
		"vs/workbench/services/update/browser/updateService.js",
		"// upstream browser update service\n",
	);

	let Report =
		Substitute::Install::With_Owner(&Root, false, ServiceOwner::LandHost);

	assert!(Report.Refused.is_empty(), "{:?}", Report.Refused);

	let Folder = Root.join(
		"vs/platform/extensionManagement/common/ExtensionGalleryService",
	);

	let Leaves: Vec<String> = Report
		.Written
		.iter()
		.filter_map(|Path| Path.strip_prefix(&Folder).ok())
		.map(|Path| Path.to_string_lossy().replace('\\', "/"))
		.collect();

	assert!(!Leaves.is_empty(), "the gallery leaf table wrote leaves");

	let mut Sorted = Leaves.clone();

	Sorted.sort();

	assert_eq!(
		Leaves, Sorted,
		"gallery leaves are written in sorted relative-path order"
	);

	Sorted.dedup();

	assert_eq!(Sorted.len(), Leaves.len(), "every leaf is written once");

	assert!(Leaves.iter().any(|Leaf| Leaf.as_str() == "Class/AbstractExtensionGalleryService.js"));

	assert!(Leaves.iter().any(|Leaf| Leaf.as_str() == "Value/AssetFetchTimeoutMs.js"));

	for Leaf in &Leaves {
		let At = Folder.join(Leaf);

		assert!(
			std::fs::metadata(&At).map(|Meta| Meta.len() > 0).unwrap_or(false),
			"installed leaf {Leaf} exists and is non-empty"
		);
	}

	Scratch::Clean::Fn(&Root);
}

use LibraryRest::{Flavor::ServiceOwner::ServiceOwner, Substitute};
use TestSupport::Scratch;

use crate::Support::Write::Fn as Write;
