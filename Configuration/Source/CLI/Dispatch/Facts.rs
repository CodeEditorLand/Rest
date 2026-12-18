//! # CLI::Dispatch::Facts: the `facts` verb
//!
//! ## What this is
//!
//! A facts-only pass: one OXC walk over the pinned source, writing the
//! product tables (services, consumers, channels, commands, keybindings, state
//! families, events, conditions, proxies, schemas) and the mine tables
//! (state families, events, keybindings, extension points, menus, mined) - no
//! tree rebuild.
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

use super::{FactTable, Record};

/// Run `facts`: one scan of the pinned source, writing the fact tables.
pub fn Fn() -> anyhow::Result<()> {
	let Store = super::Store::Path();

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

	FactTable::Mine(&Store, &Outcome);

	FactTable::Product(&Store, &Outcome);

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

	// The built-in extension catalogue: one derivation over the pinned
	// manifests, written to the store so the compile step, the runtime
	// package placement and the package manifest gate read one answer.
	let Catalog = crate::Extension::Catalog::Fn(&crate::Layout::Default::Fn());

	Record::Scoped(
		"extensions",
		crate::Extension::Catalog::Write(
			std::path::Path::new(&Store),
			&Catalog,
		),
		Catalog.Scanned,
		Catalog.Skipped,
	);

	// The manifest contributions join the surface inventory written by the
	// product pass: merge by id so neither table replaces the other.
	{
		let Path = std::path::Path::new(&Store);

		let Existing = Store::Surface::Read(Path).unwrap_or_default();

		let mut All = Existing;

		All.extend(Catalog.Surfaces.clone());

		All.sort_by(|A, B| A.Id.cmp(&B.Id));

		All.dedup_by(|A, B| A.Id == B.Id);

		Record::Plain("surfaces", Store::Surface::Write(Path, &All));
	}

	// The facts pass rewrote the state families and events the position table
	// derives from; derive it before the key space is refreshed.
	match Store::Reducer::Run(std::path::Path::new(&Store), "Position::Derive")
	{
		Ok(Text) => println!("{Text}"),

		Err(Why) => eprintln!("position not derived: {Why}"),
	}

	// Reflow the S2 rows so their covers and digests match their paths after
	// the scan.
	match Store::Reducer::Run(std::path::Path::new(&Store), "S2::Reflow") {
		Ok(Text) => println!("{Text}"),

		Err(Why) => eprintln!("S2 rows not reflowed: {Why}"),
	}

	// The facts pass changed tables; refresh the derived key space so the
	// store stays consistent for the next gate.
	match Store::Reducer::Run(std::path::Path::new(&Store), "Keys::Collect") {
		Ok(Text) => println!("{Text}"),

		Err(Why) => eprintln!("keys not collected: {Why}"),
	}

	Ok(())
}
