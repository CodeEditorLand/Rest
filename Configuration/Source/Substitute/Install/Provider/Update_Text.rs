//! # Substitute::Install::Provider::Update_Text

/// The compiled update provider.
pub(crate) fn Fn() -> &'static str {

	include_str!(concat!(
		env!("OUT_DIR"),

		"/Substitute/Provider/UpdateService.js"
	))
}

use std::path::{Path, PathBuf};

use crate::Substitute::{Contract, Materialize, Type};
