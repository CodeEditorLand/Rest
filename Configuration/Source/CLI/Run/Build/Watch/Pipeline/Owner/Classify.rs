//! # CLI::Run::Build::Watch::Pipeline::Owner::Classify: map a changed path to its owner
//!
//! ## Contract
//!
//! - `Fn(Land, Packages, Path) -> Option<Kind>`: maps a changed path to its
//!   owner (`VSCode`, `Rewrite`, `Rest`, `Rust` or `Package`); `None` when
//!   nothing owns it.
//! - When `TauriDev` is set to a true value, Mountain Rust paths classify as
//!   `None`.
//!
//! ## Limits
//!
//! - Mountain `Target`, `node_modules`, `Documentation` and
//!   `Configuration/Generated` subtrees are ignored.

/// Map a changed path to the action that owns it.
pub fn Fn(
	Land:&Path,

	Packages:&[Root::Package::RootPackageRow],

	Path:&Path,
) -> Option<Kind> {

	if Path
		.starts_with(&Land.join("Dependency/Microsoft/Dependency/Editor/src"))

	{
		return match Path.extension().and_then(|Each| Each.to_str()) {
			Some("ts" | "tsx" | "mts" | "cts") => {
				Some(Kind::VSCode(Path.to_path_buf()))
			},

			_ => None,
		};
	}

	if Path.starts_with(&Land.join("Element/Rest/Configuration/Source/Rewrite"))

	{
		return match Path.extension().and_then(|Each| Each.to_str()) {
			Some("ts" | "cts" | "css") => {
				Some(Kind::Rewrite(Path.to_path_buf()))
			},

			_ => None,
		};
	}

	if Path.starts_with(&Land.join("Element/Rest/Configuration/Source")) {
		return match Path.extension().and_then(|Each| Each.to_str()) {
			Some("ts" | "tsx" | "mts" | "cts" | "jsx" | "rs") => {
				Some(Kind::Rest(Path.to_path_buf()))
			},

			_ => None,
		};
	}

	if Path == Land.join("Element/Rest/Cargo.toml").as_path()

		|| Path == Land.join("Element/Rest/Configuration/Build.rs").as_path()

	{
		return Some(Kind::Rest(Path.to_path_buf()));
	}

	if Path.starts_with(&Land.join("Element/Mountain")) {
		if Hosted::Environment::Read::String("TauriDev")
			.is_some_and(|Value| Hosted::Text::Truthy::Fn(&Value))

		{
			return None;
		}

		let Text = Hosted::Path::Slash::Fn(&Path.to_string_lossy());

		if Text.contains("/Target/")

			|| Text.contains("/node_modules/")

			|| Text.contains("/Documentation/")

			|| Text.contains("/Configuration/Generated/")

		{
			return None;
		}

		let Name = Path.file_name().and_then(|Each| Each.to_str());

		let Extension = Path.extension().and_then(|Each| Each.to_str());

		if Extension == Some("rs")

			|| Name == Some("Cargo.toml")

			|| Path.ends_with("Configuration/Build.rs")

			|| (Path.starts_with(
				Land.join("Element/Mountain/Configuration/Source"),
			) && matches!(Extension, Some("ts" | "tsx" | "mts" | "cts")))

		{
			return Some(Kind::Rust);
		}

		return None;
	}

	for Package in Packages {
		if Path.starts_with(&Package.Dir) && Root::Watched::Fn(Package, Path) {
			return Some(Kind::Package(Package.Name.clone()));
		}
	}

	None
}

use std::path::Path;

use super::super::Kind::PipelineKindEnum as Kind;

use crate::CLI::Run::Build::Watch::Root;
