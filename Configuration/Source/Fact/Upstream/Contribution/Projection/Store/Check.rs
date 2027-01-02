//! # Fact::Upstream::Contribution::Projection::Store::Check: refuse a stale committed contribution registry
//!
//! ## Contract
//!
//! - `Fn(&Path, &Value, &str, &str) -> Result<(), String>`: re-derives from the
//!   same typed store rows, refuses error findings, renders both artifacts and
//!   verifies the committed Rust and TypeScript text in the original order
//!   without writing anything.
//! - `MUST` report the first drifted artifact finding through
//!   `Hosted::Derivation::Drift::Artifact::Verify_Text::Fn`.
//!
//! ## Limits
//!
//! - Read-only drift check; no file writes and no store publication.

/// Re-derive from the same inputs and refuse a stale committed Rust or
/// TypeScript artifact without writing anything.
pub fn Fn(
	StorePath: &Path,

	Contributions: &Value,

	Rust_Committed: &str,

	TypeScript_Committed: &str,
) -> Result<(), String> {
	let Commands_Fact = Value::Array(
		Store::Contract::Command::JSON_Rows(StorePath)
			.map_err(|Why| format!("commands fact: {Why}"))?,
	);

	let Menus_Fact = Value::Array(
		Store::Inventory::Menu::JSON_Rows(StorePath)
			.map_err(|Why| format!("menus fact: {Why}"))?,
	);

	let Keybindings_Fact = Value::Array(
		Store::Inventory::Keybinding::JSON_Rows(StorePath)
			.map_err(|Why| format!("keybindings fact: {Why}"))?,
	);

	let Routes = Read_Routes::Fn(StorePath);

	let Model = Derive::Fn(
		Contributions,
		&Commands_Fact,
		&Menus_Fact,
		&Keybindings_Fact,
		&Routes,
	)?;

	Refuse_Errors::Fn(&Model)?;

	// Render both registries concurrently, then verify in the original order so
	// the first finding is the same one a sequential pass reports.
	let (Rust_Text, TypeScript_Text) = Render::Both::Fn(&Model);

	if let Some(Finding) = Hosted::Derivation::Drift::Artifact::Verify_Text::Fn(
		Constant::Rust_Artifact_Path::Const,
		Rust_Committed,
		&Rust_Text,
		"Rest Fact",
	) {
		return Err(Finding.Detail);
	}

	if let Some(Finding) = Hosted::Derivation::Drift::Artifact::Verify_Text::Fn(
		Constant::TypeScript_Artifact_Path::Const,
		TypeScript_Committed,
		&TypeScript_Text,
		"Rest Fact",
	) {
		return Err(Finding.Detail);
	}

	Ok(())
}

use std::path::Path;

use serde_json::Value;

use super::{
	super::{Constant, Derive, Render},
	Read_Routes,
	Refuse_Errors,
};
