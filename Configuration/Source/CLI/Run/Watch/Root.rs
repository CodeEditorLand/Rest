//! # CLI::Run::Watch::Root: the Land workspace and the packages turbo builds
//!
//! ## Contract
//!
//! - `Land() -> anyhow::Result<PathBuf>`: walks up from the current directory
//!   to the directory holding `pnpm-workspace.yaml` and `Element`; refuses when
//!   none is found.
//! - `Package { Name, Dir }`: one workspace package that declares a
//!   `prepublishOnly` script.
//! - `Packages(Land) -> Vec<Package>`: reads every `Element/*/package.json` and
//!   keeps the ones with a `prepublishOnly` script, sorted by name.
//! - `Watched(Package, Path) -> bool`: whether a changed path is one of the
//!   package's turbo `prepublishOnly` inputs (`Source/**`, `Configuration/**`,
//!   `package.json`, `tsconfig*.json`, `*.config.*`), mirroring `turbo.json`;
//!   `Target`, `node_modules`, `Documentation`, `Test` and `tests` are ignored.
//!
//! ## Limits
//!
//! - Reads `package.json` as JSON; a malformed manifest is skipped, not fatal.
//! - Mirrors the turbo input list instead of parsing `turbo.json`.

use std::path::{Path, PathBuf};

/// One workspace package that turbo's `prepublishOnly` task owns.
pub struct Package {
	/// The package name from `package.json` (`@codeeditorland/sky`).
	pub Name:String,

	/// The package directory.
	pub Dir:PathBuf,
}

/// The Land root: the nearest ancestor holding `pnpm-workspace.yaml` and
/// `Element`.
///
/// # Errors
///
/// Returns an error when no ancestor is a Land workspace root.
pub fn Land() -> anyhow::Result<PathBuf> {
	let mut Dir = std::env::current_dir()?;

	loop {
		if Dir.join("pnpm-workspace.yaml").is_file()
			&& Dir.join("Element").is_dir()
		{
			return Ok(Dir);
		}

		match Dir.parent() {
			Some(Parent) => Dir = Parent.to_path_buf(),

			None => {
				return Err(anyhow::anyhow!(
					"Watch: no Land root (pnpm-workspace.yaml + Element) above {}",
					std::env::current_dir()?.display()
				));
			},
		}
	}
}

/// Every Element package that declares a `prepublishOnly` script.
pub fn Packages(Land:&Path) -> Vec<Package> {
	let mut Out:Vec<Package> = Vec::new();

	let Ok(Entries) = std::fs::read_dir(Land.join("Element")) else {
		return Out;
	};

	for Entry in Entries.flatten() {
		let Dir = Entry.path();

		if !Dir.is_dir() {
			continue;
		}

		let Ok(Text) = std::fs::read_to_string(Dir.join("package.json")) else {
			continue;
		};

		let Ok(Value) = serde_json::from_str::<serde_json::Value>(&Text) else {
			continue;
		};

		let Some(Name) = Value.get("name").and_then(|Each| Each.as_str())
		else {
			continue;
		};

		let Has = Value
			.get("scripts")
			.and_then(|Each| Each.get("prepublishOnly"))
			.and_then(|Each| Each.as_str())
			.is_some();

		if Has {
			Out.push(Package { Name:Name.to_string(), Dir });
		}
	}

	Out.sort_by(|A, B| A.Name.cmp(&B.Name));

	Out
}

/// Whether `Path` is one of `Package`'s turbo `prepublishOnly` inputs.
pub fn Watched(Package:&Package, Path:&Path) -> bool {
	let Ok(Relative) = Path.strip_prefix(&Package.Dir) else {
		return false;
	};

	let Text = Relative.to_string_lossy().replace('\\', "/");

	if Text.split('/').any(|Each| {
		matches!(
			Each,
			"Target" | "node_modules" | "Documentation" | "Test" | "tests"
		)
	}) {
		return false;
	}

	let First = Text.split('/').next().unwrap_or("");

	if matches!(First, "Source" | "Configuration") {
		return true;
	}

	let Name =
		Relative.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

	Name == "package.json"
		|| (Name.starts_with("tsconfig") && Name.ends_with(".json"))
		|| Name.contains(".config.")
}
