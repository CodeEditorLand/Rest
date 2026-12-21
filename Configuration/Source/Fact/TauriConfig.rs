//! # Fact::TauriConfig: Mountain's Tauri configuration reflected as key rows
//!
//! ## Contract
//!
//! - `Pointer`: the upstream file this collector reads
//!   (`Element/Mountain/tauri.conf.json`).
//! - `Fn(<config path>) -> Result<Vec<Row>, String>`: reads the JSON config and
//!   reflects every entry into `Common::TauriConfig::Row::Row`: `Key` (the
//!   dotted path, array elements numbered as `key[i]`), `Value` (a string as
//!   its raw text, a number/bool/null as its JSON literal, an object or array
//!   as compact JSON text), `Kind` (`string`, `number`, `bool`, `null`, `array`
//!   or `object`) and `Origin` (`Element/Mountain/tauri.conf.json:<line>`).
//! - `Write(<dir>, <rows>) -> Result<usize, String>`: writes the rows to
//!   `<dir>/tauriConfig.json` with the same pretty JSON style as
//!   `FactTable::Tree`.
//! - `MUST` emit both a container row (object/array) and a row for every nested
//!   entry, in parent-before-children order; the root object itself has no row
//!   (mechanism: recursive walk over every property and array element).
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
//!   collector runs as a side pass from `CLI::Run::Fact::Fn`, not from
//!   `Fact::Scan`.
//!
//! Because: Mountain owns the Tauri configuration and Rest needs its values
//! with provenance; reflecting the file keeps Rest from hand-writing a second
//! copy.

use std::path::{Path, PathBuf};

use serde_json::Value;

/// The Land-relative path of the Mountain config this collector reads.
pub const Pointer:&str = "Element/Mountain/tauri.conf.json";

/// Reflect Mountain's `tauri.conf.json` into key/value/kind/origin rows.
pub fn Fn(Config:&Path) -> Result<Vec<Common::TauriConfig::Row::Row>, String> {
	let Config = Resolve(Config)?;

	let Text = std::fs::read_to_string(&Config).map_err(|Cause| {
		format!("tauri config {}: {Cause}", Config.display())
	})?;

	let Root:Value = serde_json::from_str(&Text).map_err(|Cause| {
		format!("tauri config {}: {Cause}", Config.display())
	})?;

	Ok(From(&Text, &Root))
}

/// Write the reflected rows to `<Dir>/tauriConfig.json`.
///
/// # Errors
///
/// Returns a message when the directory or table file cannot be written.
pub fn Write(
	Dir:&Path,

	Rows:&[Common::TauriConfig::Row::Row],
) -> Result<usize, String> {
	std::fs::create_dir_all(Dir)
		.map_err(|Cause| format!("fact tree dir {}: {Cause}", Dir.display()))?;

	let Text = serde_json::to_string_pretty(Rows)
		.map_err(|Cause| format!("fact tree tauriConfig: {Cause}"))?;

	std::fs::write(Dir.join("tauriConfig.json"), Text)
		.map_err(|Cause| format!("fact tree write tauriConfig: {Cause}"))?;

	Ok(Rows.len())
}

/// Collect every entry of a parsed config value in parent-before-children
/// order.
pub fn From(Text:&str, Root:&Value) -> Vec<Common::TauriConfig::Row::Row> {
	let mut Out:Vec<Common::TauriConfig::Row::Row> = Vec::new();

	if let Value::Object(Map) = Root {
		for (Key, Each) in Map {
			Walk(Text, Key, Key, Each, &mut Out);
		}
	}

	Out
}

/// Walk one config value at `Path`, attributing its origin to `LineKey`.
fn Walk(
	Text:&str,

	Path:&str,

	LineKey:&str,

	Value:&Value,

	Out:&mut Vec<Common::TauriConfig::Row::Row>,
) {
	Out.push(Common::TauriConfig::Row::Row {
		Key:Path.to_string(),

		Value:Value_Text(Value),

		Kind:Kind(Value),

		Origin:Origin(Text, LineKey),
	});

	match Value {
		Value::Object(Map) => {
			for (Key, Each) in Map {
				Walk(Text, &format!("{Path}.{Key}"), Key, Each, Out);
			}
		},

		Value::Array(Items) => {
			for (Index, Each) in Items.iter().enumerate() {
				Walk(Text, &format!("{Path}[{Index}]"), LineKey, Each, Out);
			}
		},

		_ => {},
	}
}

/// The kind name of one config value.
fn Kind(Value:&Value) -> String {
	match Value {
		Value::String(_) => "string",

		Value::Number(_) => "number",

		Value::Bool(_) => "bool",

		Value::Null => "null",

		Value::Array(_) => "array",

		Value::Object(_) => "object",
	}
	.to_string()
}

/// The scalar text or compact JSON text of one config value.
fn Value_Text(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		Value::Bool(Flag) => Flag.to_string(),

		Value::Null => "null".to_string(),

		Other => serde_json::to_string(Other).unwrap_or_default(),
	}
}

/// Resolve a relative config path against the current directory.
fn Resolve(Config:&Path) -> Result<PathBuf, String> {
	if Config.is_absolute() {
		return Ok(Config.to_path_buf());
	}

	std::env::current_dir()
		.map(|Dir| Dir.join(Config))
		.map_err(|Cause| format!("tauri config cwd: {Cause}"))
}

/// The `<file>:<line>` origin of the first line containing the quoted key.
fn Origin(Text:&str, Key:&str) -> String {
	let Needle = format!("\"{Key}\"");

	let Line = Text
		.lines()
		.position(|Each| Each.contains(&Needle))
		.map(|Index| Index + 1)
		.unwrap_or(1);

	format!("{Pointer}:{Line}")
}
