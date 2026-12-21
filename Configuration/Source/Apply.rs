//! # Apply: one root, every substitution that owns a module in it
//!
//! ## Contract
//!
//! - `Fn(&Path, &[Substitute::Type::Substitution]) -> Report`: applies every
//!   moved family under `Root` with `Bundled = false` and no product policy.
//! - `Policy<'a>`: the product policy one run holds constant across every
//!   module (`Contracts`, `Bundled`, `Disable`, `Configure`, `Defines`,
//!   `Sequential`, `Services`).
//! - `Policy::Empty() -> Self`: the additive set only, no contracts.
//! - `Configured(&Path, &Policy) -> Report`: walks `Root`, selects source
//!   modules (`.js`, `.mjs`, `.cjs`, `.ts`, `.tsx`, `.jsx`), realises each
//!   through `Realize::Fn` in parallel, and writes a module only when its bytes
//!   differ.
//! - `MUST` leave a module no contract owns (`NotOwned`) unwritten, and `MUST`
//!   NOT rewrite a module whose materialised text equals its current bytes.
//! - `MUST` record a selected contract that matched no module in
//!   `Report.Refused` rather than reporting a quiet zero.
//! - `Fold(&Path, &[Define::Rule]) -> Report`: applies the fold rules to every
//!   `.js` module under `Root`; returns an empty report when `Defines` is
//!   empty.
//! - `Defines(&Path) -> Report`: resolves the store's fold rules for the active
//!   variant and folds every module under `Root`.
//! - Refuses a walk, read, write or define error, an ambiguous contract set,
//!   and a contract that cannot materialise, with the reason in
//!   `Report.Refused` (mechanism: `Realize::Outcome` match and `Result` errors
//!   recorded as `Refusal`).
//!
//! ## Limits
//!
//! - It does not run the full product policy through `Fn`; `Fn` is the
//!   unbundled, contract-only path.
//! - The walk is depth-first and sequential; realisation is parallel but folded
//!   in walk order, so the report order is deterministic.
//! - `Fold` skips non-`.js` files and does not parse them.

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
			Bundled:false,

			Configure:&[],

			Contracts,

			Defines:&[],

			Disable:&[],

			Drag:None,

			Sequential:&[],

			Services:&[],

			Skip:false,

			SkipUI:false,
		},
	)
}

/// The product policy one apply run holds constant across every module.
///
/// The named fields keep the axes from being reordered at a call site and make
/// a new axis one field rather than one more positional parameter.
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

	/// The master `Disable` gate: true skips every payload and transform.
	pub Skip:bool,

	/// The `DisableUIFixes` gate: true skips the UI/rendering payloads.
	pub SkipUI:bool,

	/// The drag/no-drag selectors extracted from the tree's CSS; `None`
	/// renders the `Drag` payload with empty lists.
	pub Drag:Option<&'a crate::Rewrite::Drag::Selectors>,
}

impl<'a> Policy<'a> {
	/// No product policy: the additive set only, no contracts.
	pub fn Empty() -> Self {
		Self {
			Bundled:false,

			Configure:&[],

			Contracts:&[],

			Defines:&[],

			Disable:&[],

			Drag:None,

			Sequential:&[],

			Services:&[],

			Skip:false,

			SkipUI:false,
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

	let Drag = Policy.Drag;

	let Sequential = Policy.Sequential;

	let Services = Policy.Services;

	let mut Report = Report::default();

	let mut Matched:bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	// Walk first (cheap), then realise files in parallel: every file is
	// independent and `par_iter().map().collect()` keeps the walk order, so
	// the report is byte-for-byte the same as the sequential one.
	let mut Paths:Vec<PathBuf> = Vec::new();

	for Each in walkdir::WalkDir::new(Root) {
		let Entry = R!(Take_Ok(Each, Each, Cause, {
			Report.Refused.push(Refusal {
				Module:R!(Root |> Lossy),

				Reason:Cause.to_string(),
			});

			continue;
		}));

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

		Paths.push(Entry.path().to_path_buf());
	}

	/// One file's contribution to the parallel report.
	struct File_Result {
		/// The identity of the contract that matched this module, if one did.
		Matched:Option<String>,

		/// The path written, when the module changed.
		Written:Option<PathBuf>,

		/// Whether the module already held the materialised text.
		Unchanged:bool,

		/// The refusal for this module, if realisation failed.
		Refused:Option<Refusal>,
	}

	use rayon::prelude::*;

	let Results:Vec<File_Result> = Paths
		.par_iter()
		.map(|Path| {
			let Module = R!(Path.as_path() |> Lossy);

			let Current = match std::fs::read_to_string(Path) {
				Ok(Each) => Each,

				Err(Cause) => {
					return File_Result {
						Matched:None,

						Refused:Some(Refusal {
							Module,

							Reason:Cause.to_string(),
						}),

						Unchanged:false,

						Written:None,
					};
				},
			};

			let MapExists =
				std::path::Path::new(&format!("{}.map", Module)).exists();

			let Realised = crate::Realize::Fn(
				&Module,
				&Current,
				&crate::Realize::Context {
					Bundled,

					Configure,

					Contracts,

					Defines,

					Disable,

					Drag,

					MapExists,

					Sequential,

					Services,

					Skip:Policy.Skip,

					SkipUI:Policy.SkipUI,
				},
			);

			let Matched_Here = match Substitute::Select::Fn(Contracts, &Module)
			{
				Substitute::Select::Selection::One(Each) => {
					Some(Each.Identity.clone())
				},

				_ => None,
			};

			let Next = match Realised {
				crate::Realize::Outcome::Realized(Each) => Each,

				crate::Realize::Outcome::Unchanged => {
					return File_Result {
						Matched:Matched_Here,

						Refused:None,

						Unchanged:true,

						Written:None,
					};
				},

				crate::Realize::Outcome::NotOwned => {
					return File_Result {
						Matched:Matched_Here,

						Refused:None,

						Unchanged:false,

						Written:None,
					};
				},

				crate::Realize::Outcome::Refused(Reason) => {
					return File_Result {
						Matched:Matched_Here,

						Refused:Some(Refusal { Module, Reason }),

						Unchanged:false,

						Written:None,
					};
				},
			};

			match Next == Current {
				true => {
					File_Result {
						Matched:Matched_Here,

						Refused:None,

						Unchanged:true,

						Written:None,
					}
				},

				false => {
					match std::fs::write(Path, &Next) {
						Ok(_) => {
							File_Result {
								Matched:Matched_Here,

								Refused:None,

								Unchanged:false,

								Written:Some(Path.to_path_buf()),
							}
						},

						Err(Cause) => {
							File_Result {
								Matched:Matched_Here,

								Refused:Some(Refusal {
									Module,

									Reason:Cause.to_string(),
								}),

								Unchanged:false,

								Written:None,
							}
						},
					}
				},
			}
		})
		.collect();

	for Each in Results {
		if let Some(Identity) = Each.Matched {
			Matched.insert(Identity);
		}

		if Each.Unchanged {
			Report.Unchanged += 1;
		}

		if let Some(Path) = Each.Written {
			Report.Written.push(Path);
		}

		if let Some(Refusal) = Each.Refused {
			Report.Refused.push(Refusal);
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
		let Entry = R!(Take_Ok_Or(Each, Each, _, continue));

		if !Entry.file_type().is_file() {
			continue;
		}

		let Path = Entry.path();

		if Path.extension().and_then(|Each| Each.to_str()) != Some("js") {
			continue;
		}

		let Text =
			R!(Take_Ok_Or(std::fs::read_to_string(Path), Each, _, continue));

		let Module = R!(Path
			.strip_prefix(Root)
			.map(|Each| Each.to_string_lossy().replace('\\', "/"))
			|> Default);

		match crate::Define::Fn(&Text, &Module, Defines) {
			Ok(Some(Next)) => {
				match std::fs::write(Path, &Next) {
					Ok(_) => Report.Written.push(Path.to_path_buf()),

					Err(Cause) => {
						Report.Refused.push(Refusal {
							Module,

							Reason:Cause.to_string(),
						})
					},
				}
			},

			Ok(None) => Report.Unchanged += 1,

			Err(Errors) => {
				Report.Refused.push(Refusal {
					Module,

					Reason:Errors.join("; "),
				})
			},
		}
	}

	Report
}

/// Resolve the store's fold rules for the active variant and fold every
/// module under `Root`.
pub fn Defines(Root:&Path) -> Report {
	let Variant = crate::Define::Variant();

	let Rules = match crate::Define::Rules(
		std::path::Path::new(&crate::CLI::Run::Store::Path()),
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
