//! # Apply::Configured: apply every moved family with an explicit representation policy

/// Apply every moved family with an explicit representation policy.
pub fn Fn(Root: &Path, Policy: &Policy) -> Report {
	let Contracts = Policy.Contracts;

	let Bundled = Policy.Bundled;

	let Disable = Policy.Disable;

	let Configure = Policy.Configure;

	let Defines = Policy.Defines;

	let Drag = Policy.Drag;

	let Sequential = Policy.Sequential;

	let Services = Policy.Services;

	let mut Report = Report::default();

	let mut Matched: bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	// Walk first (cheap), then realise files in parallel: every file is
	// independent and `par_iter().map().collect()` keeps the walk order, so
	// the report is byte-for-byte the same as the sequential one.
	let mut Paths: Vec<PathBuf> = Vec::new();

	for Each in walkdir::WalkDir::new(Root) {
		let Entry = R!(Take_Ok(Each, Each, Cause, {
			Report.Refused.push(Refusal {
				Module: R!(Root |> Lossy),

				Reason: Cause.to_string(),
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
		Matched: Option<String>,

		/// The path written, when the module changed.
		Written: Option<PathBuf>,

		/// Whether the module already held the materialised text.
		Unchanged: bool,

		/// The refusal for this module, if realisation failed.
		Refused: Option<Refusal>,
	}

	let Results: Vec<File_Result> = Paths
		.par_iter()
		.map(|Path| {
			let Module = R!(Path.as_path() |> Lossy);

			let Current = match std::fs::read_to_string(Path) {
				Ok(Each) => Each,

				Err(Cause) => {
					return File_Result {
						Matched: None,

						Refused: Some(Refusal {
							Module,

							Reason: Cause.to_string(),
						}),

						Unchanged: false,

						Written: None,
					};
				},
			};

			let MapExists =
				std::path::Path::new(&format!("{}.map", Module)).exists();

			let Realised = crate::Realize::Fn::Fn(
				&Module,
				&Current,
				&crate::Realize::Context::RealizeContextRow {
					Bundled,

					Configure,

					Contracts,

					Defines,

					Disable,

					Drag,

					MapExists,

					Sequential,

					Services,

					Skip: Policy.Skip,

					SkipUI: Policy.SkipUI,
				},
			);

			let Matched_Here = match Substitute::Select::Fn(Contracts, &Module)
			{
				Substitute::Select::Selection::SelectSelectionEnum::One(
					Each,
				) => Some(Each.Identity.clone()),

				_ => None,
			};

			let Next = match Realised {
				crate::Realize::Outcome::RealizeOutcomeEnum::Realized(Each) => {
					Each
				},

				crate::Realize::Outcome::RealizeOutcomeEnum::Unchanged => {
					return File_Result {
						Matched: Matched_Here,

						Refused: None,

						Unchanged: true,

						Written: None,
					};
				},

				crate::Realize::Outcome::RealizeOutcomeEnum::NotOwned => {
					return File_Result {
						Matched: Matched_Here,

						Refused: None,

						Unchanged: false,

						Written: None,
					};
				},

				crate::Realize::Outcome::RealizeOutcomeEnum::Refused(
					Reason,
				) => {
					return File_Result {
						Matched: Matched_Here,

						Refused: Some(Refusal { Module, Reason }),

						Unchanged: false,

						Written: None,
					};
				},
			};

			match Next == Current {
				true => {
					File_Result {
						Matched: Matched_Here,

						Refused: None,

						Unchanged: true,

						Written: None,
					}
				},

				false => {
					match Hosted::File::Writes::WriteChanged::Fn(Path, &Next) {
						Ok(true) => {
							let _ = Hosted::Scan::Cache::Invalidate_Any(Path);

							File_Result {
								Matched: Matched_Here,

								Refused: None,

								Unchanged: false,

								Written: Some(Path.to_path_buf()),
							}
						},

						Ok(false) => {
							File_Result {
								Matched: Matched_Here,

								Refused: None,

								Unchanged: true,

								Written: None,
							}
						},

						Err(Cause) => {
							File_Result {
								Matched: Matched_Here,

								Refused: Some(Refusal {
									Module,
									Reason: Cause,
								}),

								Unchanged: false,

								Written: None,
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
					Module: Each.OriginalModule.clone(),

					Reason: "no module matched this contract".to_string(),
				});
			},
		}
	}

	Report
}

use std::path::{Path, PathBuf};

use rayon::prelude::*;

use super::{
	Policy::ApplyPolicy as Policy,
	Refusal::ApplyRefusal as Refusal,
	Report::ApplyReportRow as Report,
	Source::Fn as Source,
};
use crate::Substitute;
