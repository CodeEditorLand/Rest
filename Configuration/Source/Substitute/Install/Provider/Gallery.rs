//! # Substitute::Install::Provider::Gallery: install the gallery provider and its decomposed leaves, copying the upstream module beside them first

/// Install the gallery provider and its decomposed leaves, copying the upstream
/// module beside them first.
pub(crate) fn Fn(Root: &Path, Report: &mut Report) {
	let GalleryContract = Contract::Service::ExtensionGalleryService::Fn();

	let Original = Root.join(&GalleryContract.OriginalModule);

	let Provider = Root.join(&GalleryContract.ProviderModule);

	// The provider imports the upstream class as a sibling; the copy must sit
	// beside the provider, not beside the original when those differ.
	let Native = Provider
		.parent()
		.map(|Parent| Parent.join("CELNativeExtensionGalleryService.js"))
		.unwrap_or_else(|| Root.join("CELNativeExtensionGalleryService.js"));

	let Current = match std::fs::read_to_string(&Original) {
		Ok(Text) => Text,

		Err(Cause) => {
			if Cause.kind() == std::io::ErrorKind::NotFound {
				Report.Unchanged += 1;
			} else {
				Report.Refused.push(format!("{}: {Cause}", Original.display()));
			}

			return;
		},
	};

	Record(Report, &Provider, Put(&Provider, Gallery_Text()));

	// The entry is a thin router over its decomposed leaves; place every
	// compiled leaf under the provider's sibling folder so the entry's relative
	// imports resolve in the compiled tree.
	let ProviderRoot = Provider
		.parent()
		.map(|Parent| Parent.join("ExtensionGalleryService"))
		.unwrap_or_else(|| Root.join("ExtensionGalleryService"));

	for &(Leaf, Text) in Gallery_Leaves() {
		let LeafPath = ProviderRoot.join(Leaf);

		Record(Report, &LeafPath, Put(&LeafPath, Text));
	}

	if Current.contains(GalleryMarker) {
		if !Native.is_file() {
			Report.Refused.push(format!(
				"gallery: {} is already substituted but the native copy {} is \
				 missing",
				Original.display(),
				Native.display()
			));

			return;
		}
	} else {
		Record(Report, &Native, Put(&Native, &Current));
	}

	match ReExport(&GalleryContract, GalleryMarker) {
		Ok(Text) => {
			Record(Report, &Original, Put(&Original, &Text));
		},

		Err(Reason) => {
			Report.Refused.push(format!("gallery: {Reason}"));
		},
	}
}

use std::path::{Path, PathBuf};

use crate::Substitute::{
	Contract,
	Install::{
		Contract::{
			GalleryMarker::Const as GalleryMarker,
			Report::ContractReportRowType as Report,
		},
		Provider::{
			Gallery_Leaves::Fn as Gallery_Leaves,
			Gallery_Text::Fn as Gallery_Text,
		},
		Write::{
			Put::Fn as Put,
			ReExport::Fn as ReExport,
			Record::Fn as Record,
		},
	},
	Materialize,
	Type,
};
