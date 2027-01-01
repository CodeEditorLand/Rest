//! # Apply::Defines: resolve the store's fold rules and fold every module

/// Resolve the store's fold rules for the active variant and fold every
/// module under `Root`.
pub fn Fn(Root: &Path) -> Report {

	let Variant = crate::Define::Variant::Fn();

	let Rules = match crate::Define::Rules::Fn(
		std::path::Path::new(&crate::CLI::Run::Service::Store::Path()),

		Variant.as_deref(),
	) {
		Ok(Each) => Each,

		Err(Cause) => {
			println!("refused	freeze rules: {Cause}");

			Vec::new()
		},
	};

	println!("freezes	{} fold rule(s)", Rules.len());

	Fold(Root, &Rules)
}

use std::path::Path;

use super::{Fold::Fn as Fold, Report::ApplyReportRow as Report};
