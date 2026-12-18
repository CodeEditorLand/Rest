//! # Apply: one root, every substitution that owns a module in it
//!
//! ## What this is
//!
//! Walks a root, asks `Substitute::Select` which contract owns each module,
//! materialises the winner and writes it only when the bytes differ. The
//! answer is a report: what was written, what was already correct, and every
//! contract that could not be realised.
//!
//! ## Why it exists
//!
//! The retired runner read every file and asked every plugin's matcher about
//! it, then wrote the file back inside a `try` whose failure was skipped. A
//! mandatory patch that never applied was indistinguishable from one that was
//! unnecessary. Here selection precedes reading, a refusal is a record rather
//! than a swallowed error, and an unchanged module is not rewritten.
//!
//! ## What it refuses
//!
//! - A file with no owning contract: read to be classified, never written.
//! - Two contracts for one module: reported as ambiguous, and the file is left
//!   alone.
//! - A contract that cannot materialise: reported with its reason.
//! - A write that would change nothing: counted, not performed.
//!
//! Implementation detail: the walk is synchronous and depth-first. It is the
//! reference behaviour; a parallel realisation must produce the same report
//! for the same root and contracts.

use std::path::{Path, PathBuf};

use super::Substitute;
use crate::Substitute::Type;

/// One contract that could not be realised.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
	/// The module the contract named, as the walk saw it.
	pub Module:String,

	/// Why it was refused.
	pub Reason:String,
}

/// What one run realised.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
	/// Modules whose bytes were replaced.
	pub Written:Vec<PathBuf>,

	/// Modules that already held the materialised text.
	pub Unchanged:usize,

	/// Contracts that could not be realised, with the reason.
	pub Refused:Vec<Refusal>,
}

/// Apply every moved family to every source module under `Root`, unbundled.
pub fn Fn(Root:&Path, Contracts:&[Type::Substitution]) -> Report {
	Configured(
		Root,
		&Policy {
			Contracts,

			Bundled:false,

			Disable:&[],

			Configure:&[],

			Defines:&[],

			Sequential:&[],

			Services:&[],
		},
	)
}

/// The product policy one apply run holds constant across every module.
///
/// The seven arguments `Configured` used to take were a positional list a
/// caller could reorder silently; as one value the policy is named at the call
/// site and a new axis is one field here, not one more parameter everywhere.
pub struct Policy<'a> {
	/// The substitution contracts this product selected.
	pub Contracts:&'a [Type::Substitution],

	/// Whether the product is bundled; a bundled product keeps its static
	/// graph.
	pub Bundled:bool,

	/// The disabled subjects this product selected, with their current module
	/// locators.
	pub Disable:&'a [crate::Disable::Selection],

	/// The configuration properties this product selected to flip.
	pub Configure:&'a [crate::Configure::Selection],

	/// The fold rules this product selected: `(source, export) -> literal`.
	pub Defines:&'a [crate::Define::Rule],

	/// The entry modules this product selected to load sequentially.
	pub Sequential:&'a [crate::Sequential::Selection],

	/// The service tokens this product replaces. Empty means every supplied
	/// contract; non-empty is the product's decision.
	pub Services:&'a [&'a str],
}

impl<'a> Policy<'a> {
	/// No product policy: the additive set only, no contracts.
	pub fn Empty() -> Self {
		Self {
			Contracts:&[],

			Bundled:false,

			Disable:&[],

			Configure:&[],

			Defines:&[],

			Sequential:&[],

			Services:&[],
		}
	}
}

/// Apply every moved family with an explicit representation policy.
pub fn Configured(Root:&Path, Policy:&Policy) -> Report {
	let Contracts = Policy.Contracts;

	let Bundled = Policy.Bundled;

	let Disable = Policy.Disable;

	let Configure = Policy.Configure;

	let Defines = Policy.Defines;

	let Sequential = Policy.Sequential;

	let Services = Policy.Services;

	let mut Report = Report::default();

	let mut Matched:std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	for Each in walkdir::WalkDir::new(Root) {
		let Entry = match Each {
			Ok(Each) => Each,

			Err(Cause) => {
				Report.Refused.push(Refusal {
					Module:R!(Root |> Lossy),

					Reason:Cause.to_string(),
				});

				continue;
			},
		};

		match Entry.file_type().is_file() {
			true => {},

			false => {
				continue;
			},
		}

		// A binary artifact is not a module: it is placed, never parsed.
		match Source(Entry.path()) {
			true => {},

			false => {
				continue;
			},
		}

		let Path = Entry.path();

		let Module = R!(Path |> Lossy);

		let Current = match std::fs::read_to_string(Path) {
			Ok(Each) => Each,

			Err(Cause) => {
				Report.Refused.push(Refusal {
					Module,

					Reason:Cause.to_string(),
				});

				continue;
			},
		};

		let MapExists =
			std::path::Path::new(&format!("{}.map", Module)).exists();

		let Realised = crate::Realize::Fn(
			&Module,
			&Current,
			&crate::Realize::Context {
				Contracts,

				MapExists,

				Bundled,

				Disable,

				Configure,

				Defines,

				Sequential,

				Services,
			},
		);

		match Substitute::Select::Fn(Contracts, &Module) {
			Substitute::Select::Selection::One(Each) => {
				Matched.insert(Each.Identity.clone());
			},

			_ => {},
		}

		let Next = match Realised {
			crate::Realize::Outcome::Realized(Each) => Each,

			crate::Realize::Outcome::Unchanged => {
				Report.Unchanged += 1;

				continue;
			},

			crate::Realize::Outcome::NotOwned => {
				continue;
			},

			crate::Realize::Outcome::Refused(Reason) => {
				Report.Refused.push(Refusal { Module, Reason });

				continue;
			},
		};

		match Next == Current {
			true => {
				Report.Unchanged += 1;
			},

			false => {
				match std::fs::write(Path, &Next) {
					Ok(_) => {
						Report.Written.push(Path.to_path_buf());
					},

					Err(Cause) => {
						Report.Refused.push(Refusal {
							Module,

							Reason:Cause.to_string(),
						});
					},
				}
			},
		}
	}

	// A selected contract that matched no file is a refusal, not a quiet zero:
	// the Plan asked for it and the tree does not contain it.
	for Each in Contracts {
		match Matched.contains(&Each.Identity) {
			true => {},

			false => {
				Report.Refused.push(Refusal {
					Module:Each.OriginalModule.clone(),

					Reason:"no module matched this contract".to_string(),
				});
			},
		}
	}

	Report
}

/// Whether a file is a source module rather than a binary artifact.
fn Source(Path:&Path) -> bool {
	match R!(Extension(Path)) {
		Some(Each) => {
			match Each {
				"js" | "mjs" | "cjs" | "ts" | "tsx" | "jsx" => true,

				_ => false,
			}
		},

		None => false,
	}
}

/// Apply only the store's fold rules to every JavaScript module under `Root`.
///
/// The `compile` and `land` verbs emit Land's own JavaScript; the store's
/// `Freeze` rules (`Define::Rules`) apply there the same way they do to the
/// server tree, without the server-only transforms `Configured` carries.
pub fn Fold(Root:&Path, Defines:&[crate::Define::Rule]) -> Report {
	let mut Report = Report::default();

	if Defines.is_empty() {
		return Report;
	}

	for Each in walkdir::WalkDir::new(Root) {
		let Entry = match Each {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		let Path = Entry.path();

		if Path.extension().and_then(|Each| Each.to_str()) != Some("js") {
			continue;
		}

		let Text = match std::fs::read_to_string(Path) {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		let Module = Path
			.strip_prefix(Root)
			.map(|Each| Each.to_string_lossy().replace('\\', "/"))
			.unwrap_or_default();

		match crate::Define::Fn(&Text, &Module, Defines) {
			Ok(Some(Next)) => {
				match std::fs::write(Path, &Next) {
					Ok(_) => Report.Written.push(Path.to_path_buf()),

					Err(Cause) => Report.Refused.push(Refusal {
						Module,

						Reason:Cause.to_string(),
					}),
				}
			},

			Ok(None) => Report.Unchanged += 1,

			Err(Errors) => Report.Refused.push(Refusal {
				Module,

				Reason:Errors.join("; "),
			}),
		}
	}

	Report
}

/// Resolve the store's fold rules for the active variant and fold every
/// module under `Root`.
pub fn Defines(Root:&Path) -> Report {
	let Variant = crate::Define::Variant();

	let Rules = match crate::Define::Rules(
		std::path::Path::new(&crate::CLI::Dispatch::Store::Path()),

		Variant.as_deref(),
	) {
		Ok(Each) => Each,

		Err(Cause) => {
			println!("refused	freeze rules: {Cause}");

			Vec::new()
		},
	};

	println!("freezes	{} fold rule(s)", Rules.len());

	Fold(Root, &Rules)
}
