//! # CLI::Run::Inspect::FactTable::Tree: every scanned table as one JSON file
//!
//! ## Contract
//!
//! - `Fn(<Dir>, &Fact::Scan::Outcome::Struct) -> Result<usize, String>`: writes
//!   every scanned fact table to `<Dir>` as one pretty JSON file per table
//!   (`<name>.json`), plus `meta.json` with `matched`, `scanned` and `skipped`,
//!   and returns the number of table files written.
//! - Refuses an unwritable directory or table file as `Err` with the table name
//!   in the message (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `meta.json` is not counted in the returned total.
//! - Does not read the store; every table comes from the scan outcome.

/// Write every scanned fact table to a generated tree as one JSON file per
/// table (R17): the facts exist as checked-in generated output so consumers
/// can read them without `Knowledge.redb`.
///
/// # Errors
///
/// Returns a message when the directory or a table file cannot be written.
pub fn Fn(
	Dir:&std::path::Path,

	Outcome:&crate::Fact::Scan::Outcome::Struct,
) -> Result<usize, String> {
	std::fs::create_dir_all(Dir)
		.map_err(|Cause| format!("fact tree dir {}: {Cause}", Dir.display()))?;

	let mut Count = 0usize;

	macro_rules! Table {
		($Name:expr, $Rows:expr) => {{
			let Text = serde_json::to_string_pretty(&$Rows)
				.map_err(|Cause| format!("fact tree {}: {Cause}", $Name))?;

			Hosted::File::WriteAtomic::Fn(
				&Dir.join(format!("{}.json", $Name)),
				&Text,
			)
			.map_err(|Cause| format!("fact tree write {}: {Cause}", $Name))?;

			Count += 1;
		}};
	}

	Table!("services", Outcome.Services);

	Table!("consumers", Outcome.Consumers);

	Table!("channels", Outcome.Channels);

	Table!("schemas", Outcome.Schemas);

	Table!("proxies", Outcome.Proxies);

	Table!("conditions", Outcome.Conditions);

	Table!("commands", Outcome.Commands);

	Table!("keybindings", Outcome.Keybindings);

	Table!("extensionpoints", Outcome.ExtensionPoints);

	Table!("menus", Outcome.Menus);

	Table!("statefamilies", Outcome.StateFamilies);

	Table!("events", Outcome.Events);

	Table!("surfaces", Outcome.Surfaces);

	Table!("mined", Outcome.Mined);

	Table!("promptLocations", Outcome.PromptLocations);

	Table!("constants", Outcome.Constants);

	Hosted::File::WriteAtomic::Fn(
		&Dir.join("meta.json"),
		&R!((serde_json::to_string_pretty(&serde_json::json!({
			"matched": Outcome.Matched,
			"scanned": Outcome.Scanned,
			"skipped": Outcome.Skipped,
		}))) |> Context("fact tree meta"))?,
	)
	.map_err(|Cause| format!("fact tree write meta: {Cause}"))?;

	Ok(Count)
}
