//! # CLI::Run::Build::Watch::Inject::Fn_File: patch one HTML file
//!
//! ## Contract
//!
//! - `Fn(File:&Path, Port:u16) -> bool`: patches one HTML file and returns true
//!   when its bytes changed.
//!
//! ## Limits
//!
//! - An unreadable or unwritable file is skipped (false).

/// Patch one HTML file; returns true when its bytes changed.
pub fn Fn(File: &Path, Port: u16) -> bool {
	let Ok(Text) = Hosted::Scan::File::Text(File) else {
		return false;
	};

	let Next = Patch_Text::Fn(&Text, Port);

	let Written = Hosted::File::Writes::WriteChanged::Fn(File, &Next).unwrap_or(false);

	if Written {
		let _ = Hosted::Scan::Cache::Invalidate_Any(File);
	}

	Written
}

use std::path::Path;

use super::Patch_Text;
