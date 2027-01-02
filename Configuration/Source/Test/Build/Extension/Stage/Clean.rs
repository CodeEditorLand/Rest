//! # Test::Build::Extension::Stage::Clean: remove declared stale test-only extension outputs and runner files
//!
//! ## Contract
//!
//! - `Fn(Target) -> anyhow::Result<()>`: removes the stale vscode-api-tests tree, every compile output directory and every runner file below Target.
//!
//! ## Limits
//!
//! - Only removes the declared outputs under Target.

/// Remove the declared stale test-only extension outputs and runner files.
pub(in crate::Test::Build::Extension) fn Fn(Target: &str) -> anyhow::Result<()> {
	let Target_Path = Path::new(Target);

	let API = Target_Path.join("extensions/vscode-api-tests");

	if API.is_dir() {
		std::fs::remove_dir_all(&API).map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot remove stale {}: {Cause}",
				API.display()
			)
		})?;
	}

	for Each in Compiles {
		let Output = Target_Path.join(Each.Output);

		if Output.is_dir() {
			std::fs::remove_dir_all(&Output).map_err(|Cause| {
				anyhow::anyhow!(
					"test extension: cannot remove stale {}: {Cause}",
					Output.display()
				)
			})?;
		}
	}

	for Name in Runner {
		let At = Target_Path.join(Name);

		if At.is_file() {
			std::fs::remove_file(&At).map_err(|Cause| {
				anyhow::anyhow!(
					"test extension: cannot remove stale {}: {Cause}",
					At.display()
				)
			})?;
		}
	}

	Ok(())
}

use std::path::Path;

use super::super::Catalog::Compiles::Const as Compiles;
use super::super::Catalog::Runner::Const as Runner;
