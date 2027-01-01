//! # CLI::Run::Inspect::FactTable::Tree: the scan coverage metadata row
//!
//! ## Contract
//!
//! - `Fn(<Store>, &Fact::Scan::Outcome::Struct) -> Result<usize, String>`:
//!   publishes the two reflected scan tables (`promptLocations`, `constants`)
//!   as typed `Store::Upstream::{PromptLocation, Constant}` rows in
//!   `Target/Knowledge.redb`, publishes the scan coverage (`matched`,
//!   `scanned`, `skipped`) as the `Store::Upstream::FactScan` metadata row, and
//!   returns the number of JSON table files written (`0`).
//! - `MUST NOT` write a store-backed scanned fact table as JSON: `services`,
//!   `consumers`, `channels`, `schemas`, `proxies`, `conditions`, `commands`,
//!   `keybindings`, `extensionpoints`, `menus`, `statefamilies`, `events`,
//!   `surfaces`, `mined`, `promptLocations` and `constants` are published as
//!   typed rows into the shared `Knowledge.redb` store in the same `Rest
//!   Inspect Fact` pass, and the scan coverage lives in the typed `FactScan`
//!   row instead of a staged `meta.json`.
//! - Refuses a store write failure as `Err` (mechanism: `Result`). The three
//!   writes run in one `Store::Shard::Publish` transaction for the `Upstream`
//!   shard, so the scan coverage row and the shard manifest are committed with
//!   the reflected tables and a failed write rolls the whole pass back.
//!
//! ## Limits
//!
//! - The scan coverage comes from the outcome; the store is written, not read.
//! - No staged JSON file is produced by this pass.

/// Publish `promptLocations`, `constants` and the scan coverage as typed store
/// rows in one shared transaction.
///
/// # Errors
///
/// Returns a message when a store table cannot be written.
pub fn Fn(
	Store_Path: &std::path::Path,

	Outcome: &crate::Fact::Scan::Outcome::ScanOutcomeRow,
) -> Result<usize, String> {
	Store::Shard::Publish::Fn(
		Store_Path,
		Store::Shard::Enum::StoreShardEnum::Upstream,
		|| {
			Store::Upstream::PromptLocation::Write(Store_Path, &{
				let Eliminated: Vec<Store::Upstream::PromptLocation::Type> =
					Outcome
						.PromptLocations
						.iter()
						.map(|Each| {
							Store::Upstream::PromptLocation::Type {
								Family: Each.Family.clone(),

								Name: Each.Name.clone(),

								Path: Each.Path.clone(),

								Source: Each.Source.clone(),

								Storage: Each.Storage.clone(),

								Origin: Each.Origin.clone(),
							}
						})
						.collect();

				Eliminated
			})
			.map_err(|Cause| format!("fact tree promptLocations: {Cause}"))?;

			Store::Upstream::Constant::Write(Store_Path, &{
				let Eliminated: Vec<Store::Upstream::Constant::Type> = Outcome
					.Constants
					.iter()
					.map(|Each| {
						Store::Upstream::Constant::Type {
							Name: Each.Name.clone(),

							Value: Each.Value.clone(),

							Family: Each.Family.clone(),

							Origin: Each.Origin.clone(),
						}
					})
					.collect();

				Eliminated
			})
			.map_err(|Cause| format!("fact tree constants: {Cause}"))?;

			Store::Upstream::FactScan::Write(
				Store_Path,
				&[Store::Upstream::FactScan::Type {
					Key: String::from("Rest.Fact"),

					Matched: Outcome
						.Matched
						.iter()
						.map(|(ID, Count)| {
							Store::Upstream::FactScan::FactScanMatch {
								ID: ID.clone(),

								Count: *Count,
							}
						})
						.collect(),

					Scanned: Outcome.Scanned,

					Skipped: Outcome.Skipped,
				}],
			)
			.map_err(|Cause| format!("fact tree scan coverage: {Cause}"))?;

			Ok(0)
		},
	)
}
