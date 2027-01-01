//! # CLI::Run::Inspect::FactTable::Mine: the five mined tables
//!
//! ## Contract
//!
//! - `Fn(<Store>, &Fact::Scan::Outcome::Struct)`: writes the five mined tables
//!   the `facts` verb owns (state families, events, keybindings, extension
//!   points, menus) in one shard-group publish transaction covering the
//!   `Lifecycle`, `Inventory` and `Interface` shards, and seals those shard
//!   manifests in the same commit.
//! - `MUST` report every write through `Record`, which prints `not written:
//!   {why}` on failure.
//!
//! ## Limits
//!
//! - It does not merge `mined` claims; `Fact::Fn` owns that merge.
//! - Writes only the five tables; the product tables are `Product::Fn`.

/// Write the five mined tables the `facts` verb owns in one shard-group
/// transaction.
pub fn Fn(Store:&str, Outcome:&crate::Fact::Scan::Outcome::ScanOutcomeRow) {

	let Path = std::path::Path::new(Store);

	if let Err(Why) = Store::Shard::Publish::Group::Fn(
		Path,

		&[Shard::Lifecycle, Shard::Inventory, Shard::Interface],

		|| Publish(Path, Outcome),
	) {
		eprintln!("not written: {Why}");
	}
}

/// Write the five mined tables inside the shard-group transaction.
fn Publish(
	Path:&std::path::Path,

	Outcome:&crate::Fact::Scan::Outcome::ScanOutcomeRow,
) -> Result<usize, String> {

	let Scanned = Outcome.Scanned;

	let Skipped = Outcome.Skipped;

	Record::Scoped::Fn(
		"statefamilies",

		Store::Lifecycle::StateFamily::Write(Path, &Outcome.StateFamilies),

		Scanned,

		Skipped,
	);

	Record::Plain::Fn(
		"events",

		Store::Lifecycle::Event::Write(Path, &Outcome.Events),
	);

	Record::Scoped::Fn(
		"keybindings",

		Store::Inventory::Keybinding::Write_With(
			Path,

			&Outcome.Keybindings,

			Scanned,

			Skipped,

			"rest:oxc:registerKeybinding",

			"keybindings",
		),

		Scanned,

		Skipped,
	);

	Record::Scoped::Fn(
		"extensionpoints",

		Store::Interface::ExtensionPoint::Write_With(
			Path,

			&Outcome.ExtensionPoints,

			Scanned,

			Skipped,

			"rest:oxc:registerExtensionPoint",

			"extensionpoints",
		),

		Scanned,

		Skipped,
	);

	Record::Scoped::Fn(
		"menus",

		Store::Inventory::Menu::Write_With(
			Path,

			&Outcome.Menus,

			Scanned,

			Skipped,

			"rest:oxc:appendMenuItem",

			"menus",
		),

		Scanned,

		Skipped,
	);

	Ok(0)
}

use Store::Shard::Enum::StoreShardEnum as Shard;

use crate::CLI::Run::Service::Record;
