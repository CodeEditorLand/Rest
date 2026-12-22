//! # CLI::Run::FactTable::Mine: the five mined tables
//!
//! ## Contract
//!
//! - `Fn(<Store>, &Fact::Scan::Outcome::Struct)`: writes the five mined tables
//!   the `facts` verb owns (state families, events, keybindings, extension
//!   points, menus).
//! - `MUST` report every write through `Record`, which prints `not written:
//!   {why}` on failure.
//!
//! ## Limits
//!
//! - It does not merge `mined` claims; `Fact::Fn` owns that merge.
//! - Writes only the five tables; the product tables are `Product::Fn`.

use crate::CLI::Run::Record;

/// Write the five mined tables the `facts` verb owns.
pub fn Fn(Store:&str, Outcome:&crate::Fact::Scan::Outcome::Struct) {

	let Path = std::path::Path::new(Store);

	let Scanned = Outcome.Scanned;

	let Skipped = Outcome.Skipped;

	Record::Scoped(
		"statefamilies",

		Store::StateFamily::Write(Path, &Outcome.StateFamilies),

		Scanned,

		Skipped,
	);

	Record::Plain("events", Store::Event::Write(Path, &Outcome.Events));

	Record::Scoped(
		"keybindings",

		Store::Keybinding::Write_With(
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

	Record::Scoped(
		"extensionpoints",

		Store::ExtensionPoint::Write_With(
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

	Record::Scoped(
		"menus",

		Store::Menu::Write_With(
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
}
