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
//! - `MUST` write outputs through `Projective::File::Write::Fn` and record
//!   receipts under `rest:model`/`receipts` (mechanism:
//!   `Store::Workflow::Receipt::Write_With`).
//! - Refuses an unreadable store or plan error as a partial write: `?`
//!   propagates `Err(String)` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not itself call `Model::Gate`; staleness checking is owned by
//!   `Store::Build::Model`.
//! - Does not guarantee atomic writes across files; each write is one
//!   `Projective::File::Write::Fn` call.
//!
//! Because: the projection mechanism (render, digest, write, gate) is shared;
//! the domain knowledge (which columns, which fields) belongs to Rest and is
//! declared as a plan.

pub mod Fact;

pub mod Plan;

pub mod Receipt;

/// Render and write the eight `Model/*.md` projections plus
/// `Model/Requirement.md` and `Model/Receipts.md` beside Rest's source, record
/// the requirements the plans generated and journal the run.
pub fn Emit(
	Store: &Path,

	ElementDir: &Path,

	Revision: &str,
) -> Result<Vec<PathBuf>, String> {

	let mut Out = Vec::new();

	// One row per projection: the title the requirement names, the file it is
	// written to, and its rendered text. Adding a projection is one row.
	let Rendered: Vec<(&str, &str, String)> = vec![
		(
			"Services",

			"Services.md",

			Plan::Projection::Services::Fn(Store, Revision)?,
		),

		(
			"Channels",

			"Channels.md",

			Plan::Projection::Channels::Fn(Store, Revision)?,
		),

		(
			"Schemas",

			"Schemas.md",

			Plan::Projection::Schemas::Fn(Store, Revision)?,
		),

		(
			"Proxies",

			"Proxies.md",

			Plan::Projection::Proxies::Fn(Store, Revision)?,
		),

		(
			"Conditions",

			"Conditions.md",

			Plan::Projection::Conditions::Fn(Store, Revision)?,
		),

		(
			"Commands",

			"Commands.md",

			Plan::Projection::Commands::Fn(Store, Revision)?,
		),

		(
			"Extensions",

			"Extensions.md",

			Plan::Projection::Extensions::Fn(Store, Revision)?,
		),

		(
			"Workarounds",

			"Workarounds.md",

			Plan::Projection::Workarounds::Fn(Store, Revision)?,
		),
	];

	for (_, File, Text) in &Rendered {
		Out.push(Projective::File::Write::Fn(ElementDir, File, Text)?);
	}

	// The plans generated these factors; they also generate what must hold of
	// them.
	let Requirement = Rendered
		.iter()
		.map(|(Title, File, Text)| {
			Store::Build::Model::Check::Fn(
				"Rest",

				*Title,
				*File,
				ElementDir,

				Revision,

				Text.as_str(),
			)
		})
		.collect::<Vec<_>>();

	// R17: the projections are written from the generated tree; the store rows
	// (requirements, receipt) are written only when the legacy store path is
	// enabled - nothing is created otherwise.
	if crate::Model::Fact::Legacy::Fn() && Store.is_file() {
		Store::Projection::Requirement::Write_With(
			Store,

			&Requirement,

			"rest:model",

			"requirements",
		)?;
	} else {
		println!(
			"note: model store absent ({}); requirement rows not written",

			Store.display()
		);
	}

	let Requirement_Text =
		Store::Build::Model::Requirement::Fn("Rest", Revision, &Requirement);

	Out.push(Projective::File::Write::Fn(
		ElementDir,

		"Requirement.md",

		&Requirement_Text,
	)?);

	// The journal entry for this run: what ran, on which revision, with every
	// output.
	let Output = format!(
		"{};Requirement.md={}",

		Rendered
			.iter()
			.map(|(_, File, Text)| {
				format!("{File}={}", Projective::File::Digest_Of::Fn(Text))
			})
			.collect::<Vec<_>>()
			.join(";"),

		Projective::File::Digest_Of::Fn(&Requirement_Text),
	);

	let Run = Receipt::Fn(Revision, &Output);

	if crate::Model::Fact::Legacy::Fn() && Store.is_file() {
		Store::Workflow::Receipt::Write_With(
			Store,

			&[Run.clone()],

			"rest:model",

			"receipts",
		)?;
	} else {
		println!(
			"note: model store absent ({}); receipt row not written",

			Store.display()
		);
	}

	Out.push(Projective::File::Write::Fn(
		ElementDir,

		"Receipts.md",

		&Store::Build::Model::Receipts::Fn("Rest", Revision, &[Run]),
	)?);

	Ok(Out)
}

use std::path::{Path, PathBuf};
