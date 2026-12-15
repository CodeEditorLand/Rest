//! # Model: Rest's own projection of the facts it derived
//!
//! ## What this is
//!
//! Rest renders its own `Model/` files from the store: today `Services.md`, the
//! service identifiers derived from VSCode's source, with evidence and model fields.
//!
//! ## Why it exists
//!
//! The store is working state; git holds text a reviewer can diff. Rest is the only
//! Element that reads VSCode's source, so its derivation is the only one that can say
//! how the service facts were obtained - and it writes that down in the shared
//! `Model` template's shape.
//!
//! ## What it refuses
//!
//! - An absent or unreadable store: reported by name, never projected as an empty
//!   table.
//! - A stale projection: `Model::Gate` refuses a committed file that no longer matches
//!   what the derivation renders.

use std::path::{Path, PathBuf};

/// The services projection, as text.
pub fn Services(Store:&Path, Revision:&str) -> Result<String, String> {
	let Rows = Store::Service::Read(Store)?;

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.Id.clone(),
				Each.Symbol.clone(),
				Each.Side.clone(),
				Each.Dependents.to_string(),
				format!(
					"{}:{}",
					Each.Module,
					Each.Line
						.map(|Each| Each.to_string())
						.unwrap_or_else(|| String::from("-"))
				),
			]
		})
		.collect();

	let Headers = ["Id", "Symbol", "Side", "Dependents", "Module:Line"];

	Ok(::Model::Render("Rest", "Services", Revision, &Headers, &Table))
}

/// The channels projection, as text.
pub fn Channels(Store:&Path, Revision:&str) -> Result<String, String> {
	let Rows = Store::Channel::Read(Store)?;

	let Table:Vec<Vec<String>> = Rows
		.iter()
		.map(|Each| {
			vec![
				Each.Id.clone(),
				Each.Service.clone(),
				Each.Side.clone(),
				format!(
					"{}:{}",
					Each.Module,
					Each.Line
						.map(|Each| Each.to_string())
						.unwrap_or_else(|| String::from("-"))
				),
			]
		})
		.collect();

	let Headers = ["Id", "Service", "Side", "Module:Line"];

	Ok(::Model::Render("Rest", "Channels", Revision, &Headers, &Table))
}

/// Render and write `Model/Services.md` and `Model/Channels.md` beside Rest's source.
pub fn Emit(Store:&Path, ElementDir:&Path, Revision:&str) -> Result<Vec<PathBuf>, String> {
	let mut Out = Vec::new();

	Out.push(::Model::Write(
		ElementDir,
		"Services.md",
		&Services(Store, Revision)?,
	)?);

	Out.push(::Model::Write(
		ElementDir,
		"Channels.md",
		&Channels(Store, Revision)?,
	)?);

	Ok(Out)
}
