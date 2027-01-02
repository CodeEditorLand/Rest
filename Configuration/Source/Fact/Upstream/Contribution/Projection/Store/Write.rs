//! # Fact::Upstream::Contribution::Projection::Store::Write: derive once and write both typed contribution registries
//!
//! ## Contract
//!
//! - `Fn(&Path, &Path, &Path, &Value) -> Result<usize, String>`: reads the
//!   typed command, menu and keybinding rows from the shared redb store, reads
//!   the typed route rows, derives once, refuses error findings, replaces the
//!   `Derived::ContributionRegistry` rows, renders both artifacts concurrently
//!   and writes each only when its bytes changed; returns 1.
//! - `MUST` invalidate the scan cache for each written artifact path.
//! - Refuses store, derivation, finding and write failures with `Err`.
//!
//! ## Limits
//!
//! - Write-if-changed only; no direct dispatch or rendering logic here.

/// Derive once, refuse error findings, write the typed Rust and TypeScript
/// registries when their bytes changed, and return 1.
pub fn Fn(
	RustDir: &Path,

	TypeScriptDir: &Path,

	StorePath: &Path,

	Contributions: &Value,
) -> Result<usize, String> {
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

	Store::Derived::Replace::Fn(
		StorePath,
		Store::Derived::Kind::DerivedKindEnum::ContributionRegistry,
		&Rows::Fn(&Model),
	)?;

	// The Rust and TypeScript registries are independent pure renders of the
	// same model, so they render concurrently on the shared rayon pool; the
	// two files are still written in the original order with identical error
	// precedence and byte-identical content.
	let (Rust_Text, TypeScript_Text) = Render::Both::Fn(&Model);

	let Rust_Path = RustDir.join(Constant::Artifact_Name::Const);

	Hosted::File::Writes::WriteChanged::Fn(&Rust_Path, &Rust_Text).map_err(|Why| {
		format!("contribution projection write {}: {Why}", Rust_Path.display())
	})?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(&Rust_Path);

	let TypeScript_Path = TypeScriptDir.join(Constant::TypeScript_Name::Const);

	Hosted::File::Writes::WriteChanged::Fn(&TypeScript_Path, &TypeScript_Text)
		.map_err(|Why| {
			format!(
				"contribution projection write {}: {Why}",
				TypeScript_Path.display()
			)
		})?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(&TypeScript_Path);

	Ok(1)
}

use std::path::Path;

use serde_json::Value;

use super::{
	super::{Constant, Derive, Render, Rows},
	Read_Routes,
	Refuse_Errors,
};
