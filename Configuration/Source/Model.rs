//! # Model: Rest's own projections, assembled from plans
//!
//! ## What this is
//!
//! The emit run: renders each plan in `Plan` to text, writes `Model/*.md`
//! beside Rest's source, records the requirements the plans generated, and
//! journals the run as a `Receipt` and `Receipts.md`.
//!
//! ## Why it exists
//!
//! The projection mechanism (render, digest, write, gate) is shared; the domain
//! knowledge (which columns, which fields) belongs to Rest and is declared as a
//! plan, not hand-mapped row by row. The store is working state; git holds
//! text a reviewer can diff.
//!
//! ## What it refuses
//!
//! - An absent or unreadable store: reported by name, never projected as an
//!   empty table.
//! - A stale projection: `Model::Gate` refuses a committed file that no longer
//!   matches what the derivation renders.
//! - A plan rendered twice: `Emit` calls each `Plan` render once and keeps its
//!   text for both the file and the requirement check.

pub mod Plan;

pub mod Receipt;

use std::path::{Path, PathBuf};

/// Render and write `Model/Services.md`, `Model/Channels.md`,
/// `Model/Requirements.md` beside Rest's source, and record the requirements
/// the plans generated.
pub fn Emit(
	Store:&Path,

	ElementDir:&Path,

	Revision:&str,
) -> Result<Vec<PathBuf>, String> {
	let mut Out = Vec::new();

	let Services = Plan::Services(Store, Revision)?;

	Out.push(Store::Model::Write(ElementDir, "Services.md", &Services)?);

	let Channels = Plan::Channels(Store, Revision)?;

	Out.push(Store::Model::Write(ElementDir, "Channels.md", &Channels)?);

	let Schemas = Plan::Schemas(Store, Revision)?;

	Out.push(Store::Model::Write(ElementDir, "Schemas.md", &Schemas)?);

	let Proxies = Plan::Proxies(Store, Revision)?;

	Out.push(Store::Model::Write(ElementDir, "Proxies.md", &Proxies)?);

	let Conditions = Plan::Conditions(Store, Revision)?;

	Out.push(Store::Model::Write(ElementDir, "Conditions.md", &Conditions)?);

	let Commands = Plan::Commands(Store, Revision)?;

	Out.push(Store::Model::Write(ElementDir, "Commands.md", &Commands)?);

	// The plans generated these factors; they also generate what must hold of
	// them.
	let Requirements = vec![
		Store::Model::Check(
			"Rest",
			"Services",
			"Services.md",
			ElementDir,
			Revision,
			&Services,
		),
		Store::Model::Check(
			"Rest",
			"Channels",
			"Channels.md",
			ElementDir,
			Revision,
			&Channels,
		),
		Store::Model::Check(
			"Rest",
			"Schemas",
			"Schemas.md",
			ElementDir,
			Revision,
			&Schemas,
		),
		Store::Model::Check(
			"Rest",
			"Proxies",
			"Proxies.md",
			ElementDir,
			Revision,
			&Proxies,
		),
		Store::Model::Check(
			"Rest",
			"Conditions",
			"Conditions.md",
			ElementDir,
			Revision,
			&Conditions,
		),
		Store::Model::Check(
			"Rest",
			"Commands",
			"Commands.md",
			ElementDir,
			Revision,
			&Commands,
		),
	];

	Store::Requirement::Write_With(
		Store,
		&Requirements,
		"rest:model",
		"requirements",
	)?;

	let Requirements_Text =
		Store::Model::Requirements("Rest", Revision, &Requirements);

	Out.push(Store::Model::Write(
		ElementDir,
		"Requirements.md",
		&Requirements_Text,
	)?);

	// The journal entry for this run: what ran, on which revision, with every
	// output.
	let Output = format!(
		"Services.md={};Channels.md={};Schemas.md={};Proxies.md={};Conditions.\
		 md={};Commands.md={};Requirements.md={}",
		Store::Model::Digest_Of(&Services),
		Store::Model::Digest_Of(&Channels),
		Store::Model::Digest_Of(&Schemas),
		Store::Model::Digest_Of(&Proxies),
		Store::Model::Digest_Of(&Conditions),
		Store::Model::Digest_Of(&Commands),
		Store::Model::Digest_Of(&Requirements_Text),
	);

	let Run = Receipt::Fn(Revision, &Output);

	Store::Receipt::Write_With(
		Store,
		&[Run.clone()],
		"rest:model",
		"receipts",
	)?;

	Out.push(Store::Model::Write(
		ElementDir,
		"Receipts.md",
		&Store::Model::Receipts("Rest", Revision, &[Run]),
	)?);

	Ok(Out)
}
