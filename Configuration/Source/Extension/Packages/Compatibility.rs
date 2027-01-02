//! # Extension::Packages::Compatibility: per-extension dependency compatibility facades
//!
//! ## Contract
//!
//! - `Apply(&Path) -> anyhow::Result<()>`: when the staged built-in tree has a
//!   `github/package.json`, writes a compatibility facade for
//!   `@vscode/extension-telemetry` at
//!   `<Root>/github/node_modules/@vscode/extension-telemetry`.
//! - The facade's manifest declares the `1.0.0` package contract while its
//!   `index.cjs` re-exports the installed `0.9.x` reporter class as both the
//!   named `TelemetryReporter` export (used by the ESM `github` built-in) and
//!   the default export (used by the CommonJS built-ins), so no telemetry call
//!   or authentication is stubbed and the real reporter implementation sends
//!   every event.
//! - The installed package is copied under the facade's `vendor/` directory so
//!   the facade resolves independently of the hoisted copy, while its own bare
//!   dependencies resolve from the shared staged `node_modules`.
//! - Refuses a staged `github` without an installed
//!   `@vscode/extension-telemetry` package (mechanism: `ok_or_else` returning
//!   an `anyhow::Error`).
//!
//! ## Limits
//!
//! - Only `@vscode/extension-telemetry` has a facade; other conflicting ranges
//!   still go through `Modules::Place`'s scoped copy rule.
//! - `microsoft-authentication` requires `@vscode/extension-telemetry@^0.9.8`
//!   and imports the default `TelemetryReporter` export, so it consumes the
//!   installed `0.9.x` package directly (no 1.x facade); `github` is the only
//!   1.x named-export consumer.
//! - The facade is not part of the content-addressed placement archive: it is
//!   regenerated after every `Place` call (cache hit or miss), and
//!   `Plan_Requirements` omits the `github` telemetry requirement so the real
//!   `0.9.x` package is not also placed inside `github/node_modules`.
//! - The facade manifest version `1.0.0` is the contract it serves, not a
//!   second installed distribution; the implementation stays the installed
//!   `0.9.x` reporter.

/// Write the per-extension compatibility facades for the staged built-ins.
///
/// # Errors
///
/// Returns an error when the facade cannot be written or when `github` is
/// staged but no installed `@vscode/extension-telemetry` package exists to
/// vendor.
pub(super) fn Apply(Root: &Path) -> anyhow::Result<()> {
	let Extension = Root.join("github");

	if !Extension.join("package.json").is_file() {
		return Ok(());
	}

	let Installed = Find_Installed().ok_or_else(|| {
		anyhow::anyhow!(
			"extension compatibility: github is staged but no installed \
			 @vscode/extension-telemetry package was found in the workspace \
			 node_modules"
		)
	})?;

	let Target = Extension
		.join("node_modules")
		.join("@vscode")
		.join("extension-telemetry");

	if Target.is_dir() {
		std::fs::remove_dir_all(&Target).map_err(|Cause| {
			anyhow::anyhow!(
				"remove stale compatibility facade {}: {Cause}",
				Target.display()
			)
		})?;
	} else if Target.is_file() {
		std::fs::remove_file(&Target).map_err(|Cause| {
			anyhow::anyhow!(
				"remove stale compatibility facade {}: {Cause}",
				Target.display()
			)
		})?;
	}

	std::fs::create_dir_all(&Target).map_err(|Cause| {
		anyhow::anyhow!(
			"create compatibility facade {}: {Cause}",
			Target.display()
		)
	})?;

	Copy_Directory(&Installed, &Target.join("vendor"))?;

	let Manifest_Path = Target.join("package.json");

	Hosted::File::Writes::WriteChanged::Fn(
		&Manifest_Path,
		include_str!("Compatibility/Manifest.json"),
	)
	.map_err(|Cause| {
		anyhow::anyhow!(
			"write compatibility manifest {}: {Cause}",
			Manifest_Path.display()
		)
	})?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(&Manifest_Path);

	let Index_Path = Target.join("index.cjs");

	Hosted::File::Writes::WriteChanged::Fn(
		&Index_Path,
		include_str!("Compatibility/Telemetry.cjs"),
	)
	.map_err(|Cause| {
		anyhow::anyhow!(
			"write compatibility facade {}: {Cause}",
			Index_Path.display()
		)
	})?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(&Index_Path);

	println!(
		"extensions	telemetry compatibility facade -> {}",
		Target.display()
	);

	Ok(())
}

/// Locate the installed `@vscode/extension-telemetry` package through the
/// workspace `node_modules` roots, then the crate's own installed tree.
fn Find_Installed() -> Option<PathBuf> {
	let mut Roots = crate::Modules::Roots::Fn();

	let Manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("node_modules");

	if Manifest.is_dir() && !Roots.iter().any(|Each| Each == &Manifest) {
		Roots.push(Manifest);
	}

	for Root in Roots {
		let Candidate = Root.join("@vscode").join("extension-telemetry");

		if Candidate.join("package.json").is_file() {
			return Some(Candidate);
		}
	}

	None
}

/// Copy one vendor file, streaming both files in bounded chunks through
/// `Hosted::File::Writes::CopyChanged` and creating the destination parent first.
fn Copy_File(Path: &Path, Target: &Path) -> anyhow::Result<()> {
	match Hosted::File::Writes::CopyChanged::Fn(Path, Target) {
		Ok(_) => Ok(()),

		Err(Hosted::File::Writes::CopyChanged::Fault::Read { Why, .. })
		| Err(Hosted::File::Writes::CopyChanged::Fault::Not_Utf8 { Why, .. })
		| Err(Hosted::File::Writes::CopyChanged::Fault::Write { Why, .. }) => {
			Err(anyhow::anyhow!(
				"copy telemetry vendor {} to {}: {Why}",
				Path.display(),
				Target.display()
			))
		},
	}
}

/// Copy a package tree into the facade's vendor directory, skipping nested
/// `node_modules` and following symlinked directories to their contents.
fn Copy_Directory(Source: &Path, Destination: &Path) -> anyhow::Result<()> {
	std::fs::create_dir_all(Destination).map_err(|Cause| {
		anyhow::anyhow!(
			"create compatibility vendor {}: {Cause}",
			Destination.display()
		)
	})?;

	for Entry in std::fs::read_dir(Source).map_err(|Cause| {
		anyhow::anyhow!(
			"read installed telemetry package {}: {Cause}",
			Source.display()
		)
	})? {
		let Entry = Entry.map_err(|Cause| {
			anyhow::anyhow!(
				"read installed telemetry entry in {}: {Cause}",
				Source.display()
			)
		})?;

		let Name = Entry.file_name();

		if Name.to_str() == Some("node_modules") {
			continue;
		}

		let Path = Entry.path();

		let Target = Destination.join(&Name);

		let File_Type = Entry.file_type().map_err(|Cause| {
			anyhow::anyhow!(
				"inspect installed telemetry entry {}: {Cause}",
				Path.display()
			)
		})?;

		if File_Type.is_dir() {
			Copy_Directory(&Path, &Target)?;
		} else if File_Type.is_file() {
			Copy_File(&Path, &Target)?;
		} else if File_Type.is_symlink() {
			if std::fs::metadata(&Path)
				.map_err(|Cause| {
					anyhow::anyhow!(
						"follow installed telemetry symlink {}: {Cause}",
						Path.display()
					)
				})?
				.is_dir()
			{
				Copy_Directory(&Path, &Target)?;
			} else {
				Copy_File(&Path, &Target)?;
			}
		}
	}

	Ok(())
}

use std::path::{Path, PathBuf};
