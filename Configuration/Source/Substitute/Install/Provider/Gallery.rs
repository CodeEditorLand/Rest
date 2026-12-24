//! # Substitute::Install::Provider::Gallery

use std::path::Path;
use std::path::PathBuf;

use crate::Substitute::Contract;
use crate::Substitute::Materialize;
use crate::Substitute::Type;
use crate::Substitute::Install::Contract::GalleryMarker::Const as GalleryMarker;
use crate::Substitute::Install::Contract::Report::Struct as Report;
use crate::Substitute::Install::Write::Put::Fn as Put;
use crate::Substitute::Install::Write::Record::Fn as Record;
use crate::Substitute::Install::Write::ReExport::Fn as ReExport;
use crate::Substitute::Install::Provider::Gallery_Text::Fn as Gallery_Text;


/// Install the gallery provider, copying the upstream module beside it first.
pub(crate) fn Fn(Root:&Path, Report:&mut Report) {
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
