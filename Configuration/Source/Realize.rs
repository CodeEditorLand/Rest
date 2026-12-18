//! # Realize: every selected operation that applies to one module
//!
//! ## What this is
//!
//! The dispatcher. It first asks the operations that **replace** a module
//! wholesale - disabling, substitution, the sequential loader, the loader base
//! URL - and returns their answer, because nothing of the original body remains
//! to edit. Everything else is **additive**, and additive operations compose:
//! each one receives the text the previous one produced, and the module is
//! realised once at the end.
//!
//! ## Why it exists
//!
//! The previous shape returned after the first successful transformation, so a
//! module carrying a CSS import, a package path and a dangling source map got
//! only the first rewrite. The fixture tree hid it by putting each family in
//! its own file.
//!
//! ## What it refuses
//!
//! - A refusal from any additive operation: the whole module is refused, so a
//!   half-realised file is never published.
//! - A second owner: the replacing operations are mutually exclusive, and an
//!   ambiguous contract set is refused rather than resolved by order.
//! - A silent skip: `NotOwned` means no operation applies; `Unchanged` means at
//!   least one owned the module and its text is already correct.
//!
//! Implementation detail: replacing operations run first, because a replaced
//! module has no body left to edit; the additive sequence is fixed, so the same
//! input always produces the same bytes.

use crate::{
	Disable,
	Replace,
	Rewrite,
	Sequential,
	StaticBlock,
	Strip,
	Substitute,
};

/// What the caller knows that the text does not carry.
pub struct Context<'a> {
	/// The substitution contracts this product selected.
	pub Contracts:&'a [Substitute::Type::Substitution],

	/// Whether the sibling `.map` exists for this module.
	pub MapExists:bool,

	/// Whether the product is bundled; a bundled product keeps its static
	/// graph.
	pub Bundled:bool,

	/// The disabled subjects this product selected, with their current module
	/// locators. Supplied by the caller: the compiler holds no product policy.
	pub Disable:&'a [Disable::Selection],

	/// The configuration properties this product selected to flip.
	pub Configure:&'a [crate::Configure::Selection],

	/// The fold rules this product selected: `(source, export) -> literal`.
	pub Defines:&'a [crate::Define::Rule],

	/// The entry modules this product selected to load sequentially.
	pub Sequential:&'a [Sequential::Selection],

	/// The service tokens this product replaces. Empty means every supplied
	/// contract; non-empty is the product's decision, and the module locator
	/// is then only how Rest finds the service.
	pub Services:&'a [&'a str],
}

/// What one module became.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
	/// The module's new text.
	Realized(String),

	/// A family owns the module and its text is already correct.
	Unchanged,

	/// No family owns the module.
	NotOwned,

	/// A family owns the module and could not realise it.
	Refused(String),
}

/// Realise one module through every operation that applies to it.
pub fn Fn(Module:&str, Text:&str, Context:&Context) -> Outcome {
	let Normalised = Module.replace('\\', "/");

	match Replacing(&Normalised, Text, Context) {
		Some(Each) => {
			return Each;
		},

		None => {},
	}

	Compose(&Normalised, Text, Context)
}

/// The operations that replace the module rather than edit it.
fn Replacing(Module:&str, Text:&str, Context:&Context) -> Option<Outcome> {
	match Disable::Fn(Context.Disable, Module, Text) {
		Disable::Outcome::Disabled(Each) => {
			return Some(Outcome::Realized(Each));
		},

		Disable::Outcome::AlreadyDisabled => {
			return Some(Outcome::Unchanged);
		},

		Disable::Outcome::NotOwned => {},
	}

	let Chosen =
		Substitute::Select::ForServices(Context.Contracts, Context.Services);

	match Substitute::Select::Fn(&Chosen, Module) {
		Substitute::Select::Selection::One(Each) => {
			return Some(match Substitute::Materialize::Fn(Each) {
				Substitute::Type::Materialization::Ok { Source, .. } => {
					Outcome::Realized(Source)
				},

				Substitute::Type::Materialization::Refused { Reason } => {
					Outcome::Refused(Reason)
				},
			});
		},

		Substitute::Select::Selection::Ambiguous { Identities } => {
			return Some(Outcome::Refused(format!(
				"more than one contract owns this module: {}",
				Identities.join(", ")
			)));
		},

		Substitute::Select::Selection::None => {},
	}

	match Sequential::Selected(
		Context.Sequential,
		Module,
		Text,
		Context.Bundled,
	) {
		Some(Result) => {
			return Some(match Result {
				Ok(Sequential::Outcome::Rewritten(Each)) => {
					Outcome::Realized(Each)
				},

				Ok(Sequential::Outcome::Unchanged) => Outcome::Unchanged,

				Ok(Sequential::Outcome::Refused(Reason)) => {
					Outcome::Refused(Reason)
				},

				Err(Each) => Outcome::Refused(Each.join("; ")),
			});
		},

		None => {},
	}

	match Module.ends_with(Rewrite::Loader::Module) {
		true => {
			let Loaded = match Rewrite::Loader::Fn(Text, Module) {
				Ok(Rewrite::Outcome::Rewritten(Each)) => Each,

				Ok(Rewrite::Outcome::AlreadyPresent) => Text.to_string(),

				Ok(Rewrite::Outcome::Absent) => {
					return Some(Outcome::Refused(
						"the loader base URL construction was not found"
							.to_string(),
					));
				},

				Err(Each) => {
					return Some(Outcome::Refused(Each.join("; ")));
				},
			};

			return Some(
				match Rewrite::Programs::Fn(
					&Loaded,
					Rewrite::Programs::Boot_Marker,
					&Rewrite::Programs::Boot(),
				) {
					Rewrite::Programs::Outcome::Rewritten(Each) => {
						Outcome::Realized(Each)
					},

					Rewrite::Programs::Outcome::AlreadyPresent => {
						Outcome::Unchanged
					},

					Rewrite::Programs::Outcome::Absent(Each) => {
						Outcome::Refused(format!(
							"the boot shape `{Each}` was not found"
						))
					},

					Rewrite::Programs::Outcome::Ambiguous(Each, Count) => {
						Outcome::Refused(format!(
							"the boot shape `{Each}` occurs {Count} times"
						))
					},

					Rewrite::Programs::Outcome::Refused(Cause) => {
						Outcome::Refused(format!(
							"the boot programs refused: {Cause}"
						))
					},
				},
			);
		},

		false => {},
	}

	None
}

/// The additive operations, applied in one sequence over one text.
fn Compose(Module:&str, Text:&str, Context:&Context) -> Outcome {
	let mut Current = Text.to_string();

	let mut Applied = false;

	let mut Satisfied = false;

	let mut Refused:Option<String> = None;

	match crate::Configure::Selected(Context.Configure, Module, &Current) {
		Ok(Some(Each)) => {
			Current = Each;

			Applied = true;
		},

		Ok(None) => {
			match Current.contains(crate::Configure::EditContext::Marker) {
				true => {
					Satisfied = true;
				},

				false => {},
			}
		},

		Err(Each) => {
			Refused = Some(Each.join("; "));
		},
	}

	// Fold the caller's `(source, export) -> literal` rules and prune the
	// boolean branches the substitution produced. A module no rule names is
	// left untouched (`Ok(None)`).
	match crate::Define::Fn(&Current, Module, Context.Defines) {
		Ok(Some(Each)) => {
			Current = Each;

			Applied = true;
		},

		Ok(None) => {},

		Err(Each) => {
			Refused = Some(Each.join("; "));
		},
	}

	if Module.ends_with("iconsStyleSheet.js")
		|| Module.ends_with("fileIconThemeData.js")
	{
		match Rewrite::Icon::Fn(&Current, Module) {
			Rewrite::Outcome::Rewritten(Each) => {
				Current = Each;

				Applied = true;
			},

			Rewrite::Outcome::AlreadyPresent => {
				Satisfied = true;
			},

			Rewrite::Outcome::Absent => {
				Refused = Some(
					"the stylesheet join expression was not found".to_string(),
				);
			},
		}
	}

	if Module.ends_with("workbench/contrib/output/browser/outputServices.js") {
		match Rewrite::OutputFolder::Fn(&Current) {
			Rewrite::Outcome::Rewritten(Each) => {
				Current = Each;

				Applied = true;
			},

			Rewrite::Outcome::AlreadyPresent => {
				Satisfied = true;
			},

			Rewrite::Outcome::Absent => {
				Refused = Some(
					"the output folder promise shape was not found".to_string(),
				);
			},
		}
	}

	let Chosen =
		if Module.ends_with("workbench/electron-browser/desktop.main.js") {
			Some((
				"checkpoint",
				Rewrite::Programs::Checkpoint_Marker,
				Rewrite::Programs::Checkpoint(),
			))
		} else {
			None
		};

	if let Some((Name, Marker, Steps)) = Chosen {
		match Rewrite::Programs::Fn(&Current, Marker, &Steps) {
			Rewrite::Programs::Outcome::Rewritten(Each) => {
				Current = Each;

				Applied = true;
			},

			Rewrite::Programs::Outcome::AlreadyPresent => {
				Satisfied = true;
			},

			Rewrite::Programs::Outcome::Absent(Each) => {
				Refused =
					Some(format!("the {Name} shape `{Each}` was not found"));
			},

			Rewrite::Programs::Outcome::Ambiguous(Each, Count) => {
				Refused = Some(format!(
					"the {Name} shape `{Each}` occurs {Count} times"
				));
			},

			Rewrite::Programs::Outcome::Refused(Cause) => {
				Refused = Some(format!("the {Name} programs refused: {Cause}"));
			},
		}
	}

	if Module.ends_with("platform/storage/common/storage.js") {
		match Rewrite::Programs::Fn(
			&Current,
			Rewrite::Programs::Enablement_Marker,
			&Rewrite::Programs::Enablement(),
		) {
			Rewrite::Programs::Outcome::Rewritten(Each) => {
				Current = Each;

				Applied = true;
			},

			Rewrite::Programs::Outcome::AlreadyPresent => {
				Satisfied = true;
			},

			Rewrite::Programs::Outcome::Absent(Each) => {
				Refused = Some(format!(
					"the enablement shape `{Each}` was not found"
				));
			},

			Rewrite::Programs::Outcome::Ambiguous(Each, Count) => {
				Refused = Some(format!(
					"the enablement shape `{Each}` occurs {Count} times"
				));
			},

			Rewrite::Programs::Outcome::Refused(Cause) => {
				Refused =
					Some(format!("the enablement programs refused: {Cause}"));
			},
		}
	}

	match Context.Bundled {
		false => {
			match Strip::CSS(&Current, Module) {
				Ok(Some(Each)) => {
					Current = Each;

					Applied = true;
				},

				Ok(None) => {},

				Err(Each) => {
					Refused = Some(Each.join("; "));
				},
			}
		},

		// A bundled product keeps its static imports: the bundler needs the
		// graph to extract CSS and deduplicate chunks.
		true => {},
	}

	match Strip::SourceMap(&Current, Context.MapExists) {
		Some(Each) => {
			Current = Each;

			Applied = true;
		},

		None => {},
	}

	match Replace::Fn(
		&Current,
		&Replace::NodeModules(),
		Some(Replace::NodeModulesMarker),
	) {
		Replace::Outcome::Changed { Text: Each, .. } => {
			Current = Each;

			Applied = true;
		},

		Replace::Outcome::Unchanged => {
			Satisfied = true;
		},

		Replace::Outcome::Absent(_) => {},
	}

	if Current.contains("static {") {
		match StaticBlock::Fn(&Current) {
			Ok(StaticBlock::Outcome::Rewritten(Each)) => {
				Current = Each;

				Applied = true;
			},

			Ok(StaticBlock::Outcome::AlreadyPresent) => {
				Satisfied = true;
			},

			Ok(StaticBlock::Outcome::Absent) => {},

			Err(Each) => {
				Refused = Some(Each.join("; "));
			},
		}
	}

	if Current.contains("WorkerMain") || Current.contains("Iframe.html") {
		match Rewrite::Worker::Fn(&Current, Module) {
			Ok(Rewrite::Outcome::Rewritten(Each)) => {
				Current = Each;

				Applied = true;
			},

			Ok(Rewrite::Outcome::AlreadyPresent) => {
				Satisfied = true;
			},

			Ok(Rewrite::Outcome::Absent) => {},

			Err(Each) => {
				Refused = Some(Each.join("; "));
			},
		}
	}

	match Refused {
		Some(Each) => Outcome::Refused(Each),

		None => {
			match Applied {
				true => Outcome::Realized(Current),

				false => {
					match Satisfied {
						true => Outcome::Unchanged,

						false => Outcome::NotOwned,
					}
				},
			}
		},
	}
}
