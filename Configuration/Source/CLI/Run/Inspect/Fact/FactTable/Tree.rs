//! # CLI::Run::Inspect::FactTable::Tree: the scan coverage metadata row
//!
//! ## Contract
//!
//! - `Fn(<Dir>, <Store>, &Fact::Scan::Outcome::Struct) -> Result<usize,
//!   String>`: publishes the two reflected scan tables (`promptLocations`,
//!   `constants`) as typed `Store::Upstream::{PromptLocation, Constant}` rows
//!   in `Target/Knowledge.redb`, writes `<Dir>/meta.json` with `matched`,
//!   `scanned` and `skipped`, and returns the number of JSON table files
//!   written (`0`).
//! - `MUST NOT` write a store-backed scanned fact table as JSON: `services`,
//!   `consumers`, `channels`, `schemas`, `proxies`, `conditions`, `commands`,
//!   `keybindings`, `extensionpoints`, `menus`, `statefamilies`, `events`,
//!   `surfaces`, `mined`, `promptLocations` and `constants` are published as
//!   typed rows into the shared `Knowledge.redb` store in the same `Rest
//!   Inspect Fact` pass.
//! - Refuses a store write failure or an unwritable metadata file as `Err`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `meta.json` stays the staged scan-coverage metadata until the fact
//!   snapshot moves into redb metadata.
//! - The scan coverage comes from the outcome; the store is written, not read.

/// Publish `promptLocations` and `constants` as typed store rows and write the
/// staged scan coverage metadata.
///
/// # Errors
///
/// Returns a message when a store table or the metadata file cannot be written.
pub fn Fn(
	Dir:&std::path::Path,

	Store_Path:&std::path::Path,

	Outcome:&crate::Fact::Scan::Outcome::Struct,
) -> Result<usize, String> {
	let PromptLocations:Vec<Store::Upstream::PromptLocation::Type> = Outcome
		.PromptLocations
		.iter()
		.map(|Each| {
			Store::Upstream::PromptLocation::Type {
				Family:Each.Family.clone(),

				Name:Each.Name.clone(),

				Path:Each.Path.clone(),

				Source:Each.Source.clone(),

				Storage:Each.Storage.clone(),

				Origin:Each.Origin.clone(),
			}
		})
		.collect();

	Store::Upstream::PromptLocation::Write(Store_Path, &PromptLocations)
		.map_err(|Cause| format!("fact tree promptLocations: {Cause}"))?;

	let Constants:Vec<Store::Upstream::Constant::Type> = Outcome
		.Constants
		.iter()
		.map(|Each| {
			Store::Upstream::Constant::Type {
				Name:Each.Name.clone(),

				Value:Each.Value.clone(),

				Family:Each.Family.clone(),

				Origin:Each.Origin.clone(),
			}
		})
		.collect();

	Store::Upstream::Constant::Write(Store_Path, &Constants)
		.map_err(|Cause| format!("fact tree constants: {Cause}"))?;

	std::fs::create_dir_all(Dir)
		.map_err(|Cause| format!("fact tree dir {}: {Cause}", Dir.display()))?;

	Hosted::File::WriteAtomic::Fn(
		&Dir.join("meta.json"),
		&R!((serde_json::to_string_pretty(&serde_json::json!({
			"matched": Outcome.Matched,
			"scanned": Outcome.Scanned,
			"skipped": Outcome.Skipped,
		}))) |> Context("fact tree meta"))?,
	)
	.map_err(|Cause| format!("fact tree write meta: {Cause}"))?;

	Ok(0)
}
