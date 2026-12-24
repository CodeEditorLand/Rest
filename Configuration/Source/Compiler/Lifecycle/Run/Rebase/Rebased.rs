//! # Compiler::Lifecycle::Run::Rebase::Rebased: the output-relative specifier when a specifier escapes the root
//!
//! ## Contract
//!
//! - `Fn(Specifier:&str, File:&str, Root:&str, Destination:&Path) -> Option<String>`:
//!   returns the specifier to use from `Destination` when `Specifier`, resolved
//!   against `File`'s directory, lands outside `Root`, and `None` when it stays
//!   inside `Root`.
//!
//! ## Limits
//!
//! - A specifier that resolves above the workspace root yields `None`.

/// The output-relative specifier when `Specifier` escapes `Root`.
pub(super) fn Fn(
	Specifier:&str,
	File:&str,
	Root:&str,
	Destination:&Path,
) -> Option<String> {
	let File_Path = super::Normalised::Fn(File);

	let Root_Path = super::Normalised::Fn(Root);

	let Destination_Path = super::Normalised::Fn(&Destination.to_string_lossy());

	let Directory = match File_Path.rsplit_once('/') {
		Some((Each, _)) => Each,

		None => "",
	};

	let Target = super::Resolved::Fn(Directory, Specifier)?;

	let Root_Prefix = format!("{Root_Path}/");

	if Target == Root_Path || Target.starts_with(&Root_Prefix) {
		return None;
	}

	let Output_Directory = match Destination_Path.rsplit_once('/') {
		Some((Each, _)) => Each,

		None => "",
	};

	Some(super::Relative::Fn(Output_Directory, &Target))
}

use std::path::Path;
