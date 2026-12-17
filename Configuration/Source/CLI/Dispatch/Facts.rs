//! # CLI::Dispatch::Facts: the `facts` verb
//!
//! ## What this is
//!
//! A facts-only pass: one OXC walk over the pinned source, writing the
//! state-family, event, keybinding, extension-point, menu and mined tables -
//! no tree rebuild.
//!
//! ## Why it exists
//!
//! The fact tables are the store's memory of what the pinned source declares,
//! and they can be refreshed without compiling the tree. The verb owns the
//! whole write: it reads the promoted `FactKind` rows the store carries,
//! scans once, writes each table, keeps the claims a review already made and
//! refreshes the derived key space.
//!
//! ## What it refuses
//!
//! - A table write that is silently dropped: every write is reported through
//!   `Record`, which prints `not written: {why}` on failure.
//! - An unclaimed motif lost on re-mining: the `Claimed` flag of an existing
//!   row is carried onto the fresh scan.
//! - A stale key space: `Keys::Collect` runs after the writes.

use super::Record;

/// Run `facts`: one scan of the pinned source, writing the fact tables.
pub fn Fn() -> anyhow::Result<()> {
	let Store = R!(std::env::var("LAND_STORE")
		|> Or(String::from("../../Target/Knowledge.redb")));

	let mut Kinds = crate::Facts::Kinds::Defaults();

	for Row in
		R!(Store::FactKind::Read(std::path::Path::new(&Store)) |> Default)
	{
		if Row.Claimed && !Kinds.iter().any(|Each| Each.Id == Row.Id) {
			Kinds.push(Row);
		}
	}

	let Outcome =
		crate::Facts::Scan::With(&crate::Layout::Default::Fn(), &Kinds)?;

	let Matched = Outcome
		.Matched
		.iter()
		.map(|(Id, Count)| format!("{Id}={Count}"))
		.collect::<Vec<_>>()
		.join(" ");

	println!("matched\t{Matched}");

	let Scanned = Outcome.Scanned;

	let Skipped = Outcome.Skipped;

	Record::Scoped(
		"statefamilies",
		Store::StateFamily::Write(
			std::path::Path::new(&Store),
			&Outcome.StateFamilies,
		),
		Scanned,
		Skipped,
	);

	Record::Plain(
		"events",
		Store::Event::Write(std::path::Path::new(&Store), &Outcome.Events),
	);

	Record::Scoped(
		"keybindings",
		Store::Keybinding::Write_With(
			std::path::Path::new(&Store),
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
			std::path::Path::new(&Store),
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
			std::path::Path::new(&Store),
			&Outcome.Menus,
			Scanned,
			Skipped,
			"rest:oxc:appendMenuItem",
			"menus",
		),
		Scanned,
		Skipped,
	);

	// Keep the claims a review already made: re-mining refreshes the counts
	// and the sample but never unclaims a motif.
	let Existing =
		R!(Store::Mined::Read(std::path::Path::new(&Store)) |> Default);

	let mut Mined = Outcome.Mined;

	for Row in &mut Mined {
		if Existing.iter().any(|Prev| Prev.Motif == Row.Motif && Prev.Claimed) {
			Row.Claimed = true;
		}
	}

	Record::Plain(
		"mined",
		Store::Mined::Write(std::path::Path::new(&Store), &Mined),
	);

	// The facts pass changed tables; refresh the derived key space so the
	// store stays consistent for the next gate.
	match Store::Reducer::Run(std::path::Path::new(&Store), "Keys::Collect") {
		Ok(Text) => println!("{Text}"),

		Err(Why) => eprintln!("keys not collected: {Why}"),
	}

	Ok(())
}
