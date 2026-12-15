//! # Model: Rest's own projections, assembled from plans
//!
//! ## What this is
//!
//! Rest declares its projections as `Model::Plan` values (columns + `{Field}` templates)
//! and the shared `Shared/Model` helper renders them from the store's records. Today:
//! `Services.md` and `Channels.md`.
//!
//! ## Why it exists
//!
//! The projection mechanism (render, digest, write, gate) is shared; the domain
//! knowledge (which columns, which fields) belongs to Rest and is declared here as a
//! plan, not hand-mapped row by row. The store is working state; git holds text a
//! reviewer can diff.
//!
//! ## What it refuses
//!
//! - An absent or unreadable store: reported by name, never projected as an empty
//!   table.
//! - A stale projection: `Model::Gate` refuses a committed file that no longer matches
//!   what the derivation renders.

use std::path::{Path, PathBuf};

const Services_Plan: Store::Model::Plan = Store::Model::Plan {
	Element:"Rest",

	Title:"Services",

	Columns:&[
		Store::Model::Column {
			Header:"Id",

			Template:"{Id}",
		},
		Store::Model::Column {
			Header:"Symbol",

			Template:"{Symbol}",
		},
		Store::Model::Column {
			Header:"Side",

			Template:"{Side}",
		},
		Store::Model::Column {
			Header:"Dependents",

			Template:"{Dependents}",
		},
		Store::Model::Column {
			Header:"Module:Line",

			Template:"{Module}:{Line}",
		},
	],
};

const Channels_Plan: Store::Model::Plan = Store::Model::Plan {
	Element:"Rest",

	Title:"Channels",

	Columns:&[
		Store::Model::Column {
			Header:"Id",

			Template:"{Id}",
		},
		Store::Model::Column {
			Header:"Service",

			Template:"{Service}",
		},
		Store::Model::Column {
			Header:"Side",

			Template:"{Side}",
		},
		Store::Model::Column {
			Header:"Module:Line",

			Template:"{Module}:{Line}",
		},
	],
};

/// The services projection, as text.
pub fn Services(Store:&Path, Revision:&str) -> Result<String, String> {
	let Rows = Values(&Store::Service::Read(Store)?)?;

	Ok(Store::Model::Table(&Services_Plan, Revision, &Rows))
}

/// The channels projection, as text.
pub fn Channels(Store:&Path, Revision:&str) -> Result<String, String> {
	let Rows = Values(&Store::Channel::Read(Store)?)?;

	Ok(Store::Model::Table(&Channels_Plan, Revision, &Rows))
}

/// Render and write `Model/Services.md`, `Model/Channels.md`, `Model/Requirements.md`
/// beside Rest's source, and record the requirements the plans generated.
pub fn Emit(Store:&Path, ElementDir:&Path, Revision:&str) -> Result<Vec<PathBuf>, String> {
	let mut Out = Vec::new();

	let Services = Services(Store, Revision)?;

	Out.push(Store::Model::Write(ElementDir, "Services.md", &Services)?);

	let Channels = Channels(Store, Revision)?;

	Out.push(Store::Model::Write(ElementDir, "Channels.md", &Channels)?);

	// The plans generated these factors; they also generate what must hold of them.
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
	];

	Store::Requirement::Write(Store, &Requirements, "rest:model", "requirements")?;

	Out.push(Store::Model::Write(
		ElementDir,
		"Requirements.md",
		&Store::Model::Requirements("Rest", Revision, &Requirements),
	)?);

	Ok(Out)
}

/// Record values for the plan's field templates.
fn Values<Each:serde::Serialize>(Rows:&[Each]) -> Result<Vec<serde_json::Value>, String> {
	Rows.iter()
		.map(|One| serde_json::to_value(One).map_err(|Each| format!("{Each}")))
		.collect()
}
