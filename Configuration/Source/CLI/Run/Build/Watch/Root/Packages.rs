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
pub fn Fn(Land: &Path) -> Vec<Package> {
	let mut Out: Vec<Package> = Vec::new();

	let Inputs: Vec<String> =
		match Hosted::Scan::File::Parsed::<Result<serde_json::Value, String>>(
			"watch-root-turbo-json",
			&Land.join("turbo.json"),
			|Text| {
				serde_json::from_str::<serde_json::Value>(Text)
					.map_err(|Cause| Cause.to_string())
			},
		) {
			Ok(Scanned) => {
				match Scanned.as_ref() {
					Ok(Value) => {
						let Value = Value.clone();

						R!(Value
					|> Key("tasks")
					|> Child("prepublishOnly")
					|> Child("inputs")
					|> Listed)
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

	for Dir in Hosted::Walk::Entries::Fn(&Land.join("Element")) {
		if !Dir.is_dir() {
			continue;
		}

		let Ok(Scanned) =
			Hosted::Scan::File::Parsed::<Result<serde_json::Value, String>>(
				"watch-root-package-json",
				&Dir.join("package.json"),
				|Text| {
					serde_json::from_str::<serde_json::Value>(Text)
						.map_err(|Cause| Cause.to_string())
				},
			)
		else {
			continue;
		};

		let Value = match Scanned.as_ref() {
			Ok(Value) => Value.clone(),

			Err(_) => continue,
		};

		let Some(Name) = R!(Value |> Key("name") |> Texted) else {
			continue;
		};

		if R!(Value
			|> Key("scripts")
			|> Child("prepublishOnly")
			|> Texted)
		.is_some()
		{
			Out.push(Package {
				Name: Name.to_string(),

				Dir,

				Inputs: Inputs.clone(),
			});
		}
	}

	Out.sort_by(|A, B| A.Name.cmp(&B.Name));

	Out
}

#[cfg(test)]
mod Tests {
	use super::Fn;

	#[test]
	fn scans_turbo_inputs_and_large_manifests_while_skipping_malformed() {
		let Land = std::env::temp_dir()
			.join(format!("land-watch-packages-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Land);

		std::fs::create_dir_all(Land.join("Element").join("Alpha"))
			.expect("alpha dir");

		std::fs::create_dir_all(Land.join("Element").join("Broken"))
			.expect("broken dir");

		std::fs::write(
			Land.join("turbo.json"),
			b"{\"tasks\":{\"prepublishOnly\":{\"inputs\":[\"src/**\"]}}}",
		)
		.expect("turbo write");

		let Padding = "x".repeat(200_000);

		let Manifest = format!(
			"{{\"name\":\"@land/alpha\",\"scripts\":{{\"prepublishOnly\":\"node build.js\"}},\"pad\":\"{Padding}\"}}"
		);

		std::fs::write(Land.join("Element/Alpha/package.json"), Manifest)
			.expect("alpha manifest");

		std::fs::write(Land.join("Element/Broken/package.json"), b"{not json")
			.expect("broken manifest");

		let Packages = Fn(&Land);

		assert_eq!(Packages.len(), 1);

		assert_eq!(Packages[0].Name, "@land/alpha");

		assert_eq!(Packages[0].Inputs, vec![String::from("src/**")]);

		let _ = std::fs::remove_dir_all(&Land);
	}
}

use std::path::Path;

use super::Package::RootPackageRow as Package;
