//! # Model: Rest's own projections, assembled from plans
//!
//! ## Contract
//!
//! - `Emit(<Store>, <ElementDir>, <Revision>) -> Result<Vec<PathBuf>, String>`:
//!   renders the eight projections (`Services`, `Channels`, `Schemas`,
//!   `Proxies`, `Conditions`, `Commands`, `Extensions`, `Workarounds`), writes
//!   each `Model/<File>.md`, writes `Model/Requirement.md` and
//!   `Model/Receipts.md`, records the requirement rows and journals a receipt.
//! - `MUST` render each plan once and use its text for the file, the
//!   requirement check and the journal digest (mechanism: one `Rendered`
//!   table).
//! - `MUST` write outputs through `Store::Model::Write` and record receipts
//!   under `rest:model`/`receipts` (mechanism: `Store::Receipt::Write_With`).
//! - Refuses an unreadable store or plan error as a partial write: `?`
//!   propagates `Err(String)` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not itself call `Model::Gate`; staleness checking is owned by
//!   `Store::Model`.
//! - Does not guarantee atomic writes across files; each write is one
//!   `Store::Model::Write` call.
//!
//! Because: the projection mechanism (render, digest, write, gate) is shared;
//! the domain knowledge (which columns, which fields) belongs to Rest and is
//! declared as a plan.

pub mod Plan;

pub mod Receipt;

use std::path::{Path, PathBuf};

/// Render and write the eight `Model/*.md` projections plus
/// `Model/Requirement.md` and `Model/Receipts.md` beside Rest's source, record
/// the requirements the plans generated and journal the run.
pub fn Emit(
	Store:&Path,

	ElementDir:&Path,

	Revision:&str,
) -> Result<Vec<PathBuf>, String> {
	let mut Out = Vec::new();

	// One row per projection: the title the requirement names, the file it is
	// written to, and its rendered text. Adding a projection is one row.
	let Rendered:Vec<(&str, &str, String)> = vec![
		("Services", "Services.md", Plan::Services(Store, Revision)?),
		("Channels", "Channels.md", Plan::Channels(Store, Revision)?),
		("Schemas", "Schemas.md", Plan::Schemas(Store, Revision)?),
		("Proxies", "Proxies.md", Plan::Proxies(Store, Revision)?),
		("Conditions", "Conditions.md", Plan::Conditions(Store, Revision)?),
		("Commands", "Commands.md", Plan::Commands(Store, Revision)?),
		("Extensions", "Extensions.md", Plan::Extensions(Store, Revision)?),
		("Workarounds", "Workarounds.md", Plan::Workarounds(Store, Revision)?),
	];

	for (_, File, Text) in &Rendered {
		Out.push(Store::Model::Write(ElementDir, File, Text)?);
	}

	// The plans generated these factors; they also generate what must hold of
	// them.
	let Requirement = Rendered
		.iter()
		.map(|(Title, File, Text)| {
			Store::Model::Check(
				"Rest",
				*Title,
				*File,
				ElementDir,
				Revision,
				Text.as_str(),
			)
		})
		.collect::<Vec<_>>();

	Store::Requirement::Write_With(
		Store,
		&Requirement,
		"rest:model",
		"requirements",
	)?;

	let Requirement_Text =
		Store::Model::Requirement("Rest", Revision, &Requirement);

	Out.push(Store::Model::Write(
		ElementDir,
		"Requirement.md",
		&Requirement_Text,
	)?);

	// The journal entry for this run: what ran, on which revision, with every
	// output. Same order and spelling as before the table, so the receipt
	// digest is unchanged.
	let Output = format!(
		"{};Requirement.md={}",
		Rendered
			.iter()
			.map(|(_, File, Text)| {
				format!("{File}={}", Store::Model::Digest_Of(Text))
			})
			.collect::<Vec<_>>()
			.join(";"),
		Store::Model::Digest_Of(&Requirement_Text),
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
