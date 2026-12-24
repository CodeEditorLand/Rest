//! # Substitute::Install::Provider::Update_Text


/// The compiled update provider.
pub(crate) fn Fn() -> &'static str {
	include_str!(concat!(
		env!("OUT_DIR"),
		"/Substitute/Provider/UpdateService.js"
	))
}

use std::path::Path;
use std::path::PathBuf;

use crate::Substitute::Contract;
use crate::Substitute::Materialize;
use crate::Substitute::Type;
