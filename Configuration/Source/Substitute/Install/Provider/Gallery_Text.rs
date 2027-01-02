//! # Substitute::Install::Provider::Gallery_Text

/// The compiled extension-gallery provider entry.
pub(crate) fn Fn() -> &'static str {
	include_str!(concat!(
		env!("OUT_DIR"),
		"/Substitute/Provider/ExtensionGalleryService.js"
	))
}

use std::path::{Path, PathBuf};

use crate::Substitute::{Contract, Materialize, Type};
