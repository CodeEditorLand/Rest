//! # Replace: exact literal rewrites with an idempotence marker
//!
//! ## Contract
//!
//! - `Fn(Text: &str, Rules: &[Rule], Marker: Option<&str>) -> Outcome`: applies
//!   each rule at most once, replaces the first occurrence of its `Find`, and
//!   prepends `<Marker>` when the text changed.
//! - `MUST` return `Unchanged` when a supplied marker is already present
//!   (mechanism: `Text.contains` + early `return`).
//! - Refuses an absent literal: reported in `Outcome::Absent` or
//!   `Outcome::Changed.Absent`, never counted as applied (mechanism:
//!   `contains`/`match`).
//! - Refuses a second application: the marker is the evidence and the text is
//!   returned unchanged.
//!
//! ## Limits
//!
//! - Owns literal text only; a rewrite that must recognise a structure belongs
//!   in `Patch`, computed from an AST node.
//! - Replaces the first occurrence of each literal, not every occurrence.
//! - The marker check is a plain substring test, not a parsed comment.
//!
//! Implementation detail: the first occurrence of each literal is replaced; a
//! rule that must apply everywhere is a different operation and is not spelled
//! here.

/// One literal rewrite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {

	/// The exact text to find.
	pub Find:String,

	/// The text that replaces it.
	pub With:String,
}

/// What one replacement pass did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {

	/// The text changed; these literals were absent and were not applied.
	Changed {
		/// The new text.
		Text:String,

		/// The literals that were not found.
		Absent:Vec<String>,
	},

	/// The marker was already present, so nothing was rewritten.
	Unchanged,

	/// No literal matched; carries the literals that were absent.
	Absent(Vec<String>),
}

/// Apply the rules once, or report the literals that were absent.
pub fn Fn(Text:&str, Rules:&[Rule], Marker:Option<&str>) -> Outcome {

	match Marker {
		Some(Each) => {
			match Text.contains(Each) {
				true => {
					return Outcome::Unchanged;
				},

				false => {},
			}
		},

		None => {},
	}

	let mut Next = Text.to_string();

	let mut Applied = false;

	let mut Absent:Vec<String> = Vec::new();

	for Each in Rules {
		match Next.contains(&Each.Find) {
			true => {
				Next = Next.replacen(&Each.Find, &Each.With, 1);

				Applied = true;
			},

			false => {
				Absent.push(Each.Find.clone());
			},
		}
	}

	match Applied {
		true => {
			Outcome::Changed {
				Absent,

				Text:match Marker {
					Some(Each) => format!("{}\n{}", Each, Next),

					None => Next,
				},
			}
		},

		false => Outcome::Absent(Absent),
	}
}

/// The two package-root layouts this product differs between.
///
/// Upstream resolves its package dependencies one directory above the compiled
/// tree (`vs/../../...`); the deployed layout puts them one above the module
/// root (`vs/../...`). The four rules are not four facts - they are one
/// difference between two layouts, applied to four names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageRoot {

	/// The layout the source was written for.
	pub Original:&'static str,

	/// The layout the selected artifact uses.
	pub Selected:&'static str,
}

/// The package names that hang off the root.
pub const Packages:&[&str] = &[
	"extensions",

	"node_modules",

	"node_modules.asar",

	"node_modules.asar.unpacked",
];

/// The witness layout: upstream against the current deployment.
pub fn Witness() -> PackageRoot {

	PackageRoot { Original:"vs/../../", Selected:"vs/../" }
}

/// The rules implied by one difference of layout.
pub fn Rules(Root:&PackageRoot) -> Vec<Rule> {

	let mut Each:Vec<Rule> = Vec::new();

	for Package in Packages {
		Each.push(Rule {
			Find:format!("'{}{}'", Root.Original, Package),

			With:format!("'{}{}'", Root.Selected, Package),
		});
	}

	Each
}

/// The witness rules: the four corrections for the witness layout.
pub fn NodeModules() -> Vec<Rule> { Rules(&Witness()) }

/// The marker the node-modules rewrite carries.
pub const NodeModulesMarker:&str = "/* __LAND_NODE_MODULES_PATH_PATCHED__ */";
