//! # Test::Build::Extension::Stage::Carry: copy the vscode-api-tests fixtures and the runner closure verbatim
//!
//! ## Contract
//!
//! - `Fn(Dependency, Target) -> anyhow::Result<(Vec<File_Row>, Vec<File_Row>)>`: carries every catalog file or directory recursively, copies every runner file and returns the fixture and runner rows sorted by path.
//!
//! ## Limits
//!
//! - Refuses a missing fixture or runner source; harness files are not copied here.

/// Copy the `vscode-api-tests` fixtures and the runner closure verbatim.
pub(in crate::Test::Build::Extension) fn Fn(
	Dependency: &Path,

	Target: &Path,
) -> anyhow::Result<(Vec<File_Row>, Vec<File_Row>)> {
	let mut Fixtures: Vec<File_Row> = Vec::new();

	for Each in Carries {
		let From = Dependency.join(Each.Source);

		if Each.Directory {
			if !From.is_dir() {
				return Err(anyhow::anyhow!(
					"test extension: fixture directory missing at {}",
					From.display()
				));
			}

			for Walked in walkdir::WalkDir::new(&From).sort_by_file_name() {
				let Walked = Walked.map_err(|Cause| {
					anyhow::anyhow!(
						"test extension: cannot walk {}: {Cause}",
						From.display()
					)
				})?;

				if !Walked.file_type().is_file() {
					continue;
				}

				let Relative = Walked
					.path()
					.strip_prefix(Dependency)
					.map_err(|Cause| {
						anyhow::anyhow!(
							"test extension: fixture escapes root: {Cause}"
						)
					})?
					.to_string_lossy()
					.replace('\\', "/");

				Fixtures.push(Copy_One(Dependency, Target, &Relative)?);
			}
		} else {
			if !From.is_file() {
				return Err(anyhow::anyhow!(
					"test extension: fixture file missing at {}",
					From.display()
				));
			}

			Fixtures.push(Copy_One(Dependency, Target, Each.Source)?);
		}
	}

	Fixtures.sort_by(|A, B| A.Path.cmp(&B.Path));

	let mut Runner_Rows: Vec<File_Row> = Vec::new();

	for Name in Runner {
		let From = Dependency.join(Name);

		if !From.is_file() {
			return Err(anyhow::anyhow!(
				"test extension: runner file missing at {}",
				From.display()
			));
		}

		Runner_Rows.push(Copy_One(Dependency, Target, Name)?);
	}

	Runner_Rows.sort_by(|A, B| A.Path.cmp(&B.Path));

	Ok((Fixtures, Runner_Rows))
}

use std::path::Path;

use super::super::Catalog::Carries::Const as Carries;
use super::super::Catalog::Runner::Const as Runner;
use super::super::Row::File_Row::Struct as File_Row;
use super::Copy_One::Fn as Copy_One;
