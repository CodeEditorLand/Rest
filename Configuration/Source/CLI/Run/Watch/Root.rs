//! # CLI::Run::Watch::Root: the Land workspace and the packages turbo builds
//!
//! ## Contract
//!
//! - `Land() -> anyhow::Result<PathBuf>`: walks up from the current directory
//!   to the directory holding `pnpm-workspace.yaml` and `Element`; refuses when
//!   none is found.
//! - `Package { Name, Dir, Inputs }`: one workspace package that declares a
//!   `prepublishOnly` script, carrying the `prepublishOnly` input globs read
//!   from `turbo.json`.
//! - `Packages(Land) -> Vec<Package>`: reads every `Element/*/package.json` and
//!   keeps the ones with a `prepublishOnly` script, sorted by name; attaches
//!   the `tasks.prepublishOnly.inputs` list from `turbo.json`.
//! - `Watched(Package, Path) -> bool`: whether a changed path matches the
//!   package's `prepublishOnly` input globs (`!` negations win; matching uses
//!   `Exclude::Pattern::Matches`).
//!
//! ## Limits
//!
//! - Reads `package.json` as JSON; a malformed manifest is skipped, not fatal.
//! - Reads `turbo.json` once per `Packages` call; a missing or malformed file
//!   yields no inputs (nothing watched).

use std::path::{Path, PathBuf};

use crate::Exclude::Pattern;

/// One workspace package that turbo's `prepublishOnly` task owns.
pub struct Package {
	/// The package name from `package.json` (`@codeeditorland/sky`).
	pub Name:String,

	/// The package directory.
	pub Dir:PathBuf,

	/// The `tasks.prepublishOnly.inputs` globs from `turbo.json`.
	pub Inputs:Vec<String>,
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

	let Inputs:Vec<String> =
		match std::fs::read_to_string(Land.join("turbo.json")) {
			Ok(Text) => {
				match serde_json::from_str::<serde_json::Value>(&Text) {
					Ok(Value) => {
						Value
							.get("tasks")
							.and_then(|Each| Each.get("prepublishOnly"))
							.and_then(|Each| Each.get("inputs"))
							.and_then(|Each| Each.as_array())
							.map(|Each| {
								Each.iter()
									.filter_map(|Each| {
										Each.as_str().map(str::to_string)
									})
									.collect()
							})
							.unwrap_or_default()
					},

					Err(_) => Vec::new(),
				}
			},

			Err(_) => Vec::new(),
		};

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
			Out.push(Package {
				Name:Name.to_string(),

				Dir,

				Inputs:Inputs.clone(),
			});
		}
	}

	Out.sort_by(|A, B| A.Name.cmp(&B.Name));

	Out
}

/// Whether `Path` matches `Package`'s turbo `prepublishOnly` inputs.
pub fn Watched(Package:&Package, Path:&Path) -> bool {
	let Ok(Relative) = Path.strip_prefix(&Package.Dir) else {
		return false;
	};

	let Text = Relative.to_string_lossy().replace('\\', "/");

	let Matches = |Pattern_Text:&str| Pattern::Matches(&Text, Pattern_Text);

	if Package
		.Inputs
		.iter()
		.filter_map(|Each| Each.strip_prefix('!'))
		.any(|Each| Matches(Each))
	{
		return false;
	}

	Package
		.Inputs
		.iter()
		.filter(|Each| !Each.starts_with('!'))
		.any(|Each| Matches(Each))
}
