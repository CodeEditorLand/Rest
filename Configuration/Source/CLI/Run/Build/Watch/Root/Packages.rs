//! # CLI::Run::Build::Watch::Root::Packages: the turbo-owned Element packages
//!
//! ## Contract
//!
//! - `Fn(&Path) -> Vec<Package>`: reads every `Element/*/package.json` and
//!   keeps the ones with a `prepublishOnly` script, sorted by name; attaches
//!   the `tasks.prepublishOnly.inputs` list from `turbo.json`.
//!
//! ## Limits
//!
//! - Reads `package.json` as JSON; a malformed manifest is skipped, not fatal.
//! - Reads `turbo.json` once per call; a missing or malformed file yields no
//!   inputs (nothing watched).

/// Every Element package that declares a `prepublishOnly` script.
pub fn Fn(Land:&Path) -> Vec<Package> {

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

		if Value
			.get("scripts")
			.and_then(|Each| Each.get("prepublishOnly"))
			.and_then(|Each| Each.as_str())
			.is_some()

		{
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

use std::path::Path;

use super::Package::Struct as Package;
