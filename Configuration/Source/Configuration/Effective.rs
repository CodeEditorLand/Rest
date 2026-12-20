//! # Effective: the compiler profile, with where each value came from
//!
//! ## Contract
//!
//! - `Fn(EditorRoot) -> Option<Declared>`: reads `src/tsconfig.base.json` and,
//!   when readable, `src/tsconfig.json`, merges the second over the first, and
//!   returns the declared settings; `ExtendsResolved` is true only when the
//!   second file was read.
//! - `Resolve(Declared, Product, Fallback) -> Effective`: answers one setting
//!   with its origin - `Declared` when the product choice equals the declared
//!   value ignoring ASCII case, `Inherited` when only the declaration states
//!   it, `Override` otherwise.
//! - Refuses a missing or malformed base document: `None` (mechanism: `Option`
//!   from `Read`).
//! - `MUST NOT` guess a setting the document does not declare: `None`
//!   (mechanism: `Option` fields on `Declared`).
//!
//! ## Limits
//!
//! - Only the two files are read; an `extends` key is not parsed, and
//!   `ExtendsResolved` records only whether `src/tsconfig.json` was read.
//! - Only the string and boolean options listed on `Declared` are read.
//!
//! Because: without the origin, a default and a decision are
//! indistinguishable, and a later stage can silently reintroduce a value
//! nobody chose.

use std::path::Path;

/// Where a value came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {

	/// The file declares it directly.
	Declared,

	/// Only the declaration states it; the product inherits that value.
	Inherited,

	/// The product selected it: either it differs from the declared value, or
	/// nothing was declared and `Fallback` supplied it.
	Override,
}

/// One effective setting and its provenance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effective {

	/// The value in force.
	pub Value:String,

	/// Where that value came from.
	pub Origin:Origin,

	/// The upstream value, when the product overrode it.
	pub Declared:Option<String>,
}

/// The upstream settings this module reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Declared {

	/// `compilerOptions.target`.
	pub Target:Option<String>,

	/// `compilerOptions.module`.
	pub Module:Option<String>,

	/// `compilerOptions.moduleResolution`.
	pub ModuleResolution:Option<String>,

	/// `compilerOptions.experimentalDecorators`, as written.
	pub ExperimentalDecorators:Option<bool>,

	/// `compilerOptions.useDefineForClassFields`.
	pub UseDefineForClassFields:Option<bool>,

	/// `compilerOptions.sourceMap`.
	pub SourceMap:Option<bool>,

	/// `compilerOptions.removeComments`.
	pub RemoveComments:Option<bool>,

	/// Whether the document's `extends` could be followed.
	pub ExtendsResolved:bool,
}

/// Read the declared settings of a pinned Editor source tree.
pub fn Fn(EditorRoot:&Path) -> Option<Declared> {

	let Base = Read(&EditorRoot.join("src/tsconfig.base.json"))?;

	let Extending = Read(&EditorRoot.join("src/tsconfig.json"));

	let mut Settings =
		Declared { ExtendsResolved:false, ..Declared::default() };

	Merge(&mut Settings, &Base);

	match Extending {
		Some(Each) => {
			Merge(&mut Settings, &Each);

			Settings.ExtendsResolved = true;
		},

		None => {},
	}

	Some(Settings)
}

/// Resolve one setting against the declared value, a product choice and a
/// fallback when neither exists.
pub fn Resolve(
	Declared:Option<String>,

	Product:Option<String>,

	Fallback:&str,
) -> Effective {

	match (Product, Declared) {
		(Some(Chosen), Some(Upstream)) => {
			match Chosen.eq_ignore_ascii_case(&Upstream) {
				true => {
					Effective {
						Declared:Some(Upstream),

						Origin:Origin::Declared,

						Value:Chosen,
					}
				},

				false => {
					Effective {
						Declared:Some(Upstream),

						Origin:Origin::Override,

						Value:Chosen,
					}
				},
			}
		},

		(Some(Chosen), None) => {
			Effective { Declared:None, Origin:Origin::Override, Value:Chosen }
		},

		(None, Some(Upstream)) => {
			Effective {
				Declared:Some(Upstream.clone()),

				Origin:Origin::Inherited,

				Value:Upstream,
			}
		},

		(None, None) => {
			Effective {
				Declared:None,

				Origin:Origin::Override,

				Value:Fallback.to_string(),
			}
		},
	}
}

/// Parse one document, or `None` when it cannot be read.
fn Read(Path:&Path) -> Option<serde_json::Value> {

	let Text = std::fs::read_to_string(Path).ok()?;

	serde_json::from_str(&Text).ok()
}

/// Copy the string-valued options a document declares.
fn Merge(Settings:&mut Declared, Document:&serde_json::Value) {

	let Options =
		R!(Take_Some_Or(R!(Document |> Key("compilerOptions")), Each, {
			return;
		}));

	Settings.Target = Text(Options, "target").or(Settings.Target.clone());

	Settings.Module = Text(Options, "module").or(Settings.Module.clone());

	Settings.ModuleResolution =
		Text(Options, "moduleResolution").or(Settings.ModuleResolution.clone());

	Settings.ExperimentalDecorators = Flag(Options, "experimentalDecorators")
		.or(Settings.ExperimentalDecorators);

	Settings.UseDefineForClassFields = Flag(Options, "useDefineForClassFields")
		.or(Settings.UseDefineForClassFields);

	Settings.SourceMap = Flag(Options, "sourceMap").or(Settings.SourceMap);

	Settings.RemoveComments =
		Flag(Options, "removeComments").or(Settings.RemoveComments);
}

/// One string option.
fn Text(Options:&serde_json::Value, Key:&str) -> Option<String> {

	R!(Options |> Key(Key) |> Texted |> Map(|Each| Each.to_string()))
}

/// One boolean option.
fn Flag(Options:&serde_json::Value, Key:&str) -> Option<bool> {

	R!(Options |> Key(Key) |> Flagged)
}
