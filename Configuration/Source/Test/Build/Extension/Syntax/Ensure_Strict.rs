//! # Test::Build::Extension::Syntax::Ensure_Strict: prepend use strict to every .js file below Root that lacks it
//!
//! ## Contract
//!
//! - `Fn(Root) -> anyhow::Result<()>`: collects `.js` files sorted and writes `"use strict";\n` through `Hosted::File::Writes::WriteChanged` only to files that lack the directive.
//!
//! ## Limits
//!
//! - Only `.js` files; writes only when changed.

/// Prepend `"use strict";\n` to every `.js` file below `Root` that lacks it.
pub(in crate::Test::Build::Extension) fn Fn(Root: &Path) -> anyhow::Result<()> {
	let mut Files: Vec<PathBuf> = Vec::new();

	Collect_Js(Root, &mut Files)?;

	Files.sort();

	for File in Files {
		let Text = std::fs::read_to_string(&File).map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot read {}: {Cause}",
				File.display()
			)
		})?;

		if Has_Strict_Directive(&Text) {
			continue;
		}

		Hosted::File::Writes::WriteChanged::Fn(
			&File,
			&format!("\"use strict\";\n{Text}"),
		)
		.map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot write {}: {Cause}",
				File.display()
			)
		})?;
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use super::Has_Strict_Directive::Fn as Has_Strict_Directive;
use super::super::Stage::Collect_Js::Fn as Collect_Js;
