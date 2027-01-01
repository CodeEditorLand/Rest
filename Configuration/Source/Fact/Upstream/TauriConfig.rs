//! # Fact::Upstream::TauriConfig: Mountain's Tauri configuration reflected as key rows
//!
//! ## Contract
//!
//! - Declares the leaves: `Pointer` (the config path), `Resolve` (a relative
//!   path against the current directory), `From` (a parsed value as rows),
//!   `Walk` (one value and its children), `Kind` and `Value` (the cell texts),
//!   `Origin` (the `<file>:<line>` line of a key) and `Write` (the JSON table).
//! - `Fn(<config path>) -> Result<Vec<Row>, String>`: reads the JSON config and
//!   reflects every entry into `Common::TauriConfig::Row::Row`: `Key` (the
//!   dotted path, array elements numbered as `key[i]`), `Value` (a string as
//!   its raw text, a number/bool/null as its JSON literal, an object or array
//!   as compact JSON text), `Kind` (`string`, `number`, `bool`, `null`, `array`
//!   or `object`) and `Origin` (`Element/Mountain/tauri.conf.json:<line>`).
//! - `MUST` emit both a container row (object/array) and a row for every nested
//!   entry, in parent-before-children order; the root object itself has no row
//!   (mechanism: `From`/`Walk`).
//! - `MUST` carry the origin of every row (mechanism: `Origin`), found by
//!   searching the file text for the first line containing the quoted key; an
//!   array element uses the line of the enclosing key.
//! - Refuses an unreadable or unparsable file with `Err`.
//!
//! ## Limits
//!
//! - Locates origins by text search, not a span-tracking parser: a duplicated
//!   key name resolves to its first occurrence in the file, and array elements
//!   share the enclosing key's line.
//! - `tauri.conf.json` lies outside Rest's pinned VS Code source scan, so this
//!   collector runs as a side pass from `CLI::Run::Inspect::Fact::Fn`, not from
//!   `Fact::Scan`.
//!
//! Because: Mountain owns the Tauri configuration and Rest needs its values
//! with provenance; reflecting the file keeps Rest from hand-writing a second
//! copy.

pub mod From;

pub mod Kind;

pub mod Origin;

pub mod Pointer;

pub mod Resolve;

pub mod Value;

pub mod Walk;

pub mod Write;

/// Reflect Mountain's `tauri.conf.json` into key/value/kind/origin rows.
pub fn Fn(Config:&Path) -> Result<Vec<Common::TauriConfig::Row::Row>, String> {

	let Config = Resolve::Fn(Config)?;

	Hosted::Scan::Cache::Ensure_Bound(&Config);

	let Scanned = Hosted::Scan::File::Parsed::<
		Result<(String, serde_json::Value), String>,

	>("rest-tauri-config", &Config, |Text| {
		serde_json::from_str::<serde_json::Value>(Text)
			.map(|Root| (Text.to_string(), Root))
			.map_err(|Cause| {
				format!("tauri config {}: {Cause}", Config.display())
			})
	})
	.map_err(|Cause| format!("tauri config {}: {Cause}", Config.display()))?;

	match Scanned.as_ref() {
		Ok((Text, Root)) => Ok(From::Fn(Text, Root)),

		Err(Why) => Err(Why.clone()),
	}
}

use std::path::Path;
