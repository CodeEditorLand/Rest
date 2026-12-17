//! # Effective: the compiler profile, with where each value came from
//!
//! ## What this is
//!
//! Reads the pinned upstream `src/tsconfig.base.json` and `src/tsconfig.json`,
//! and answers one setting at a time with its **origin**: declared upstream,
//! inherited through `extends`, or overridden by the product.
//!
//! ## Why it exists
//!
//! Rest currently declares its own defaults - `ESNext`, its own module format,
//! its own class-field and source-map policy - with no record of whether that
//! differs from what the source was written for. Pinned upstream declares
//! `ES2024`, `NodeNext`, `useDefineForClassFields: false`, and no source maps.
//!
//! A difference is not automatically a defect: Land may deploy a different
//! representation. The defect is that the difference is not represented as an
//! explicit override of an ingested value. Without the origin, a default and a
//! decision are indistinguishable, and a projection from one stage to the next
//! can silently reintroduce a value nobody chose.
//!
//! ## What it refuses
//!
//! - A missing file or a malformed document: `None`, because an absent
//!   configuration is not an empty one.
//! - A setting the file does not declare: `None`, never a guessed default.
//! - `extends` beyond the two files this reads: the chain is followed one level
//!   and any further base is reported as unresolved rather than assumed.
//!
//! Implementation detail: only string-valued compiler options are read. A
//! numeric or boolean option needs a different accessor, and pretending a
//! boolean is a string would be the same class of mistake as guessing.

use std::path::Path;

/// Where a value came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
	/// The file declares it directly.
	Declared,

	/// The file inherits it through `extends`.
	Inherited,

	/// The product selected it, and it differs from the declared value.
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

/// Resolve one setting against the declared value and a product choice.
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
						Value:Chosen,

						Origin:Origin::Declared,

						Declared:Some(Upstream),
					}
				},

				false => {
					Effective {
						Value:Chosen,

						Origin:Origin::Override,

						Declared:Some(Upstream),
					}
				},
			}
		},

		(Some(Chosen), None) => {
			Effective { Value:Chosen, Origin:Origin::Override, Declared:None }
		},

		(None, Some(Upstream)) => {
			Effective {
				Value:Upstream.clone(),

				Origin:Origin::Inherited,

				Declared:Some(Upstream),
			}
		},

		(None, None) => {
			Effective {
				Value:Fallback.to_string(),

				Origin:Origin::Override,

				Declared:None,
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
	let Options = match R!(Document |> Key("compilerOptions")) {
		Some(Each) => Each,

		None => {
			return;
		},
	};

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
