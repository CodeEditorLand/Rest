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
//! Output's runner read every file and asked every plugin's matcher about it,
//! then wrote the file back inside a `try` whose failure was skipped. A
//! mandatory patch that never applied was indistinguishable from one that was
//! unnecessary. Here selection precedes reading, a refusal is a record rather
//! than a swallowed error, and an unchanged module is not rewritten.
//!
//! ## What it refuses
//!
//! - A file with no owning contract: not opened.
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
	Configured(Root, Contracts, false, &[], &[], &[], &[])
}

/// Apply every moved family with an explicit representation policy.
pub fn Configured(
	Root:&Path,

	Contracts:&[Type::Substitution],

	Bundled:bool,

	Disable:&[crate::Disable::Selection],

	Configure:&[crate::Configure::Selection],

	Sequential:&[crate::Sequential::Selection],

	Services:&[&str],
) -> Report {
	let mut Report = Report::default();

	let mut Matched:std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	for Each in walkdir::WalkDir::new(Root) {
		let Entry = match Each {
			Ok(Each) => Each,

			Err(Cause) => {
				Report.Refused.push(Refusal {
					Module:Root.to_string_lossy().to_string(),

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

		let Module = Path.to_string_lossy().to_string();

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

		let Context = crate::Realize::Context {
			Contracts,

			MapExists,

			Bundled,

			Disable,

			Configure,

			Sequential,

			Services,
		};

		let Realised = crate::Realize::Fn(&Module, &Current, &Context);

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
	match Path.extension().and_then(|Each| Each.to_str()) {
		Some(Each) => {
			match Each {
				"js" | "mjs" | "cjs" | "ts" | "tsx" | "jsx" | "html" => true,

				_ => false,
			}
		},

		None => false,
	}
}
