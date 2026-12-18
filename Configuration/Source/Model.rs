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
//! - A projection written in one place and checked in another: the write, the
//!   requirement and the journal digest all read one `Rendered` table.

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
	let Requirements = Rendered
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
	// output. Same order and spelling as before the table, so the receipt
	// digest is unchanged.
	let Output = format!(
		"{};Requirements.md={}",
		Rendered
			.iter()
			.map(|(_, File, Text)| {
				format!("{File}={}", Store::Model::Digest_Of(Text))
			})
			.collect::<Vec<_>>()
			.join(";"),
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
