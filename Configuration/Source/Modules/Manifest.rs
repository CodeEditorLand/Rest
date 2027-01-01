//! # Modules::Manifest: read package manifests and their declared edges
//!
//! ## Contract
//!
//! - `Read(&Path) -> Option<Value>` / `Read_At(&Path) -> Option<Value>`: parse
//!   a `package.json` file, or `<directory>/package.json`, returning `None`
//!   when it is absent, unreadable or not JSON; the file is parsed from a
//!   buffered reader without first buffering the whole text.
//! - `Dependencies(&Value) -> Vec<Declared>`: the runtime dependency edges of
//!   one manifest, `dependencies` first and then `optionalDependencies`, each
//!   name kept once (a name present in both stays required).
//! - `Entries(&Value, <Field>) -> Vec<(String, String)>`: one dependency map as
//!   `(name, range)`, a non-string range read as `*`.
//! - `Parse_Spec(<"name@range">) -> (String, String)`: split the catalogue's
//!   `name@range` row spelling back into its name and range, with `*` for an
//!   unconstrained entry and a scoped name kept whole.
//! - `Text`/`Name`/`Version`/`Main`/`Object`: the manifest fields every
//!   consumer reads, with one missing-field rule.
//!
//! ## Limits
//!
//! - Only the fields the placement and compile stages read are interpreted;
//!   other manifest keys are left in the parsed value.
//! - `package.nls.json` placeholder resolution is the manifest scan's concern,
//!   not this reader's.

use std::path::Path;

use serde_json::{Map, Value};

/// One dependency declaration read from a package manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Declared {
	/// The package name as declared.
	pub(crate) Name: String,

	/// The declared npm-style range (`*` when the manifest value is not a
	/// string).
	pub(crate) Range: String,

	/// Whether the edge came from `optionalDependencies` (and no required
	/// `dependencies` entry of the same name shadowed it).
	pub(crate) Optional: bool,
}

/// Parse one `package.json` file, or `None` when it is absent, unreadable or
/// not JSON.
pub(crate) fn Read(File: &Path) -> Option<Value> {
	let File = std::fs::File::open(File).ok()?;

	serde_json::from_reader(std::io::BufReader::new(File)).ok()
}

/// Parse one manifest text, or `None` when it is not JSON.
pub(crate) fn Parse(Raw: &str) -> Option<Value> {
	serde_json::from_str(Raw).ok()
}

/// Parse `<Directory>/package.json`, or `None` when it is absent, unreadable
/// or not JSON.
pub(crate) fn Read_At(Directory: &Path) -> Option<Value> {
	Read(&Directory.join("package.json"))
}

/// One string field of a manifest, when present.
pub(crate) fn Text(Manifest: &Value, Key: &str) -> Option<String> {
	Manifest.get(Key).and_then(|Each| Each.as_str()).map(str::to_string)
}

/// The manifest's declared package name.
pub(crate) fn Name(Manifest: &Value) -> Option<String> {
	Text(Manifest, "name")
}

/// The manifest's declared version.
pub(crate) fn Version(Manifest: &Value) -> Option<String> {
	Text(Manifest, "version")
}

/// The manifest's declared `main` script.
pub(crate) fn Main(Manifest: &Value) -> Option<String> {
	Text(Manifest, "main")
}

/// One object-valued field of a manifest, when present.
pub(crate) fn Object<'a>(
	Manifest: &'a Value,

	Key: &str,
) -> Option<&'a Map<String, Value>> {
	Manifest.get(Key).and_then(|Each| Each.as_object())
}

/// One dependency map as `(name, range)` pairs, a non-string range read as
/// `*`.
pub(crate) fn Entries(Manifest: &Value, Field: &str) -> Vec<(String, String)> {
	let Some(Map) = Object(Manifest, Field) else {
		return Vec::new();
	};

	Map.iter()
		.map(|(Name, Range)| {
			(Name.clone(), Range.as_str().unwrap_or("*").to_string())
		})
		.collect()
}

/// The runtime dependency edges of one manifest: `dependencies` first, then
/// `optionalDependencies`, each name kept once. A name present in both stays
/// required, matching the placement queue order.
pub(crate) fn Dependencies(Manifest: &Value) -> Vec<Declared> {
	let mut Out: Vec<Declared> = Vec::new();

	for (Field, Optional) in
		[("dependencies", false), ("optionalDependencies", true)]
	{
		for (Name, Range) in Entries(Manifest, Field) {
			if Out.iter().any(|Each| Each.Name == Name) {
				continue;
			}

			Out.push(Declared { Name, Range, Optional });
		}
	}

	Out
}

/// The catalogue's `name@range` spelling of one declared edge.
pub(crate) fn Spec(Name: &str, Range: &str) -> String {
	format!("{Name}@{Range}")
}

/// Split the catalogue's `name@range` row spelling into its name and range.
///
/// A scoped name (`@scope/name@1.0.0`) splits on its final `@`; an entry with
/// no range keeps its whole name and becomes unconstrained (`*`).
pub(crate) fn Parse_Spec(Spec: &str) -> (String, String) {
	match Spec.rsplit_once('@') {
		Some((Name, Range)) if !Name.is_empty() => {
			(Name.to_string(), Range.to_string())
		},

		_ => (Spec.to_string(), String::from("*")),
	}
}

#[cfg(test)]
mod Tests {
	use super::{Dependencies, Parse_Spec};

	#[test]
	fn spec_round_trips_scoped_and_unconstrained_names() {
		assert_eq!(
			Parse_Spec("@scope/name@^1.2.3"),
			(String::from("@scope/name"), String::from("^1.2.3"))
		);

		assert_eq!(
			Parse_Spec("@scope/name"),
			(String::from("@scope/name"), String::from("*"))
		);

		assert_eq!(
			Parse_Spec("plain"),
			(String::from("plain"), String::from("*"))
		);
	}

	#[test]
	fn required_dependency_shadows_optional_of_same_name() {
		let Manifest = serde_json::json!({
			"dependencies": {"both": "^1.0.0", "only": "2.0.0"},
			"optionalDependencies": {"both": "^2.0.0", "maybe": "3.0.0"}
		});

		let Edges = Dependencies(&Manifest);

		assert_eq!(Edges.len(), 3);

		let Both = Edges
			.iter()
			.find(|Each| Each.Name == "both")
			.expect("required edge");

		assert_eq!(Both.Range, "^1.0.0");

		assert!(!Both.Optional);

		assert!(
			!Edges
				.iter()
				.find(|Each| Each.Name == "only")
				.expect("required edge")
				.Optional
		);

		assert!(
			Edges
				.iter()
				.find(|Each| Each.Name == "maybe")
				.expect("optional edge")
				.Optional
		);
	}
}
