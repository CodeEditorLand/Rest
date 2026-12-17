//! # Replace: exact literal rewrites with an idempotence marker
//!
//! ## What this is
//!
//! A rule is a literal string and its replacement. `Fn` applies each rule at
//! most once, records the rules whose literal was absent, and prepends a marker
//! so a second run reports `Unchanged` instead of rewriting again.
//!
//! ## Why it exists
//!
//! Several retired transforms were literal replacements wearing a regex: a
//! quoted path constant, a marker comment, a fixed identifier. A regex is the
//! wrong tool for those - it can match text the transform never meant to own -
//! and a bare `String.replace` silently succeeds when the literal is gone.
//! Naming the literal, refusing when it is absent, and marking the result keeps
//! the rewrite exact and makes its disappearance a reported fact.
//!
//! ## What it refuses
//!
//! - A rule whose literal is absent: returned in `Absent`, never counted as
//!   applied.
//! - A second application: the marker is the evidence, and the text is returned
//!   unchanged.
//! - A regex: this module owns literal text only. A rewrite that needs to
//!   recognise a structure belongs in `Patch`, computed from an AST node.
//!
//! Implementation detail: the first occurrence of each literal is replaced,
//! matching the transforms this replaces. A rule that must apply everywhere is
//! a different operation and is not spelled here.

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

	/// The marker was already present, or no literal matched.
	Unchanged,

	/// No literal matched.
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
			let Text = match Marker {
				Some(Each) => format!("{}\n{}", Each, Next),

				None => Next,
			};

			Outcome::Changed { Text, Absent }
		},

		false => Outcome::Absent(Absent),
	}
}

/// The four resource paths `vs/base/common/network.js` hard-codes one segment
/// too deep for the product's tree.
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

/// The witness rules: the four corrections the retired pipeline wrote by hand.
pub fn NodeModules() -> Vec<Rule> { Rules(&Witness()) }

/// The marker `NodeModules` prepends.
pub const NodeModulesMarker:&str = "/* __LAND_NODE_MODULES_PATH_PATCHED__ */";
