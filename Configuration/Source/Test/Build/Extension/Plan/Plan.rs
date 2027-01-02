//! # Test::Build::Extension::Plan::Plan: discover and hash every .ts source below the compile roots
//!
//! ## Contract
//!
//! - `Fn(Dependency) -> anyhow::Result<Vec<Plan_Entry>>`: walks every compile root in sorted order, skips declaration files and `Skip` prefixes, maps output extensions, assigns suite ownership and hashes each source stream.
//!
//! ## Limits
//!
//! - Discovery only; entries are sorted by `Source` and nothing is written.

/// Discover and hash every `.ts` source below the compile roots.
pub(in crate::Test::Build::Extension) fn Fn(Dependency: &str) -> anyhow::Result<Vec<Plan_Entry>> {
	let Upstream = Path::new(Dependency);

	let mut Entries: Vec<Plan_Entry> = Vec::new();

	for Each in Compiles {
		let Input = Upstream.join(Each.Source);

		if !Input.is_dir() {
			return Err(anyhow::anyhow!(
				"test extension: source root `{}` does not exist at {}",
				Each.Source,
				Input.display()
			));
		}

		for Walked in walkdir::WalkDir::new(&Input).sort_by_file_name() {
			let Walked = Walked.map_err(|Cause| {
				anyhow::anyhow!(
					"test extension: cannot walk {}: {Cause}",
					Input.display()
				)
			})?;

			if !Walked.file_type().is_file() {
				continue;
			}

			let Path = Walked.path();

			let Name = Path
				.file_name()
				.map(|Each| Each.to_string_lossy().into_owned())
				.unwrap_or_default();

			if !Name.ends_with(".ts")
				|| Name.ends_with(".d.ts")
				|| Name.ends_with(".d.mts")
				|| Name.ends_with(".d.cts")
			{
				continue;
			}

			let Relative = Path
				.strip_prefix(&Input)
				.map_err(|Cause| {
					anyhow::anyhow!(
						"test extension: source escapes root: {Cause}"
					)
				})?
				.to_string_lossy()
				.replace('\\', "/");

			if Each.Skip.iter().any(|Prefix| Relative.starts_with(*Prefix)) {
				continue;
			}

			let Some(Output_Relative) = Output_Relative(&Relative) else {
				return Err(anyhow::anyhow!(
					"test extension: unsupported source extension {Relative}"
				));
			};

			let Source = format!("{}/{}", Each.Source, Relative);

			let Output = format!("{}/{}", Each.Output, Output_Relative);

			let Test = Name.ends_with(".test.ts");

			let Suite = Suite_Of(Each.ID, &Relative).map(str::to_string);

			let (Source_SHA256, Source_Bytes) =
				Hosted::Digest::Stream::Read(Path).map_err(|Cause| {
					anyhow::anyhow!(
						"test extension: cannot read {}: {Cause}",
						Path.display()
					)
				})?;

			Entries.push(Plan_Entry {
				Extension: Each.Extension.to_string(),

				Output,

				Path: Path.to_path_buf(),

				Source,

				Source_Bytes,

				Source_SHA256,

				Suite,

				Test,
			});
		}
	}

	Entries.sort_by(|A, B| A.Source.cmp(&B.Source));

	Ok(Entries)
}

use std::path::Path;

use super::super::Catalog::Compiles::Const as Compiles;
use super::Entry::Struct as Plan_Entry;
use super::Output_Relative::Fn as Output_Relative;
use super::Suite_Of::Fn as Suite_Of;
