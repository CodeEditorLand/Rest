//! # Realize: every selected operation that applies to one module
//!
//! ## Contract
//!
//! - `Fn(Module: &str, Text: &str, Context: &Context) -> Outcome`: runs the
//!   replacing operations first (`Disable`, `Substitute`, `Sequential`,
//!   `Rewrite::Loader`) and otherwise composes the additive operations in fixed
//!   order over one text.
//! - `Context`: the product selections and facts the text does not carry.
//! - `Outcome`: `Realized(Text)`, `Unchanged`, `NotOwned` or `Refused(Reason)`.
//! - Additive operations are non-fatal per operation: a refusing pass records
//!   its reason and leaves the text from earlier passes in place (mechanism:
//!   `Refused` collects reasons while `Current` keeps the applied text). The
//!   module is `Realized` when any additive operation applied, and `Refused`
//!   (with the joined reasons) only when none applied.
//! - `MUST NOT` let two replacing operations both own a module: ambiguous
//!   contract sets are refused rather than resolved by order (mechanism:
//!   `Substitute::Select::Selection::Ambiguous` -> `Refused`).
//! - Records a missing anchor in an owned additive rewrite as a refusal
//!   (mechanism: `State` with a refusal text), reported as `Refused` only when
//!   no other additive operation applied; the worker URL rewrite treats absence
//!   as a silent no-op.
//! - `Expose::Fn` runs for the three modules `Expose::Owns` accepts
//!   (`vs/workbench/browser/web.main.js`,
//!   `vs/workbench/browser/web.factory.js`,
//!   `vs/workbench/electron-browser/desktop.main.js`) only when `Context.Skip`
//!   is false; its `Rewritten`/`Unchanged` map to applied/satisfied like the
//!   other additive passes and it never refuses.
//! - `MUST` distinguish `NotOwned` (no operation applies) from `Unchanged` (at
//!   least one owned the module and the text is already correct).
//!
//! ## Limits
//!
//! - Does not check that the resulting text parses; each operation parses what
//!   it needs.
//! - The additive sequence is fixed, so the same input always produces the same
//!   bytes; operations cannot be reordered by the caller.
//!
//! Cohesive mechanism: `Fn`, `Replacing` and `Compose` share `Context` and
//! `Outcome` and dispatch one module through the fixed operation sequence.
//!
//! Because: additive operations must compose so a module carrying several
//! shapes gets every applicable rewrite, while replacing operations leave no
//! body to edit.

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

	/// The master `Disable` gate: true skips every payload and transform.
	pub Skip:bool,

	/// The `DisableUIFixes` gate: true skips the UI/rendering payloads.
	pub SkipUI:bool,

	/// The drag/no-drag selectors extracted from the tree's CSS; `None`
	/// renders the `Drag` payload with empty lists.
	pub Drag:Option<&'a crate::Rewrite::Drag::Selectors>,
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

	let Owned_Chosen;

	match Substitute::Select::Fn(
		{
			let Eliminated:&[Substitute::Type::Substitution] =
				if Context.Services.is_empty() {
					Context.Contracts
				} else {
					Owned_Chosen = Substitute::Select::ForServices(
						Context.Contracts,
						Context.Services,
					);

					&Owned_Chosen
				};

			Eliminated
		},
		Module,
	) {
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

			let Booted = match Rewrite::Program::Apply_Boot(&Loaded) {
				Rewrite::Program::Effect::Rewritten(Each) => Some(Each),

				Rewrite::Program::Effect::Satisfied => None,

				Rewrite::Program::Effect::Refused(Reason) => {
					return Some(Outcome::Refused(Reason));
				},
			};

			let After_Boot = Booted.as_deref().unwrap_or(&Loaded);

			return Some(
				match Rewrite::Payload::Apply(
					Module,
					After_Boot,
					Context.Skip,
					Context.SkipUI,
				) {
					Some(Rewrite::Program::Effect::Rewritten(Each)) => {
						Outcome::Realized(Each)
					},

					Some(Rewrite::Program::Effect::Satisfied) => {
						match Booted {
							Some(Each) => Outcome::Realized(Each),

							None => Outcome::Unchanged,
						}
					},

					Some(Rewrite::Program::Effect::Refused(Reason)) => {
						Outcome::Refused(Reason)
					},

					None => {
						match Booted {
							Some(Each) => Outcome::Realized(Each),

							None => Outcome::Unchanged,
						}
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
	let mut Current:std::borrow::Cow<'_, str> =
		std::borrow::Cow::Borrowed(Text);

	let mut Applied = false;

	let mut Satisfied = false;

	let mut Refused:Vec<String> = Vec::new();

	match crate::Configure::Selected(Context.Configure, Module, &Current) {
		Ok(Some(Each)) => {
			Current = std::borrow::Cow::Owned(Each);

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
			Refused.push(Each.join("; "));
		},
	}

	// Apply the caller's `(source, export) -> literal` rules: substitute
	// matching reads and fold the constant-tested branches. A module no rule
	// names is left untouched (`Ok(None)`).
	match crate::Define::Fn(&Current, Module, Context.Defines) {
		Ok(Some(Each)) => {
			Current = std::borrow::Cow::Owned(Each);

			Applied = true;
		},

		Ok(None) => {},

		Err(Each) => {
			Refused.push(Each.join("; "));
		},
	}

	if Module.ends_with("iconsStyleSheet.js")
		|| Module.ends_with("fileIconThemeData.js")
	{
		State(
			Rewrite::Icon::Fn(&Current, Module),
			Some("the stylesheet join expression was not found"),
			&mut Current,
			&mut Applied,
			&mut Satisfied,
			&mut Refused,
		);
	}

	if Module.ends_with("workbench/contrib/output/browser/outputServices.js") {
		State(
			Rewrite::OutputFolder::Fn(&Current),
			Some("the output folder promise shape was not found"),
			&mut Current,
			&mut Applied,
			&mut Satisfied,
			&mut Refused,
		);
	}

	if let Some(Effect) =
		Rewrite::Program::Apply(Module, &Current, Context.Drag)
	{
		match Effect {
			Rewrite::Program::Effect::Rewritten(Each) => {
				Current = std::borrow::Cow::Owned(Each);

				Applied = true;
			},

			Rewrite::Program::Effect::Satisfied => {
				Satisfied = true;
			},

			Rewrite::Program::Effect::Refused(Reason) => {
				Refused.push(Reason);
			},
		}
	}

	if let Some(Effect) =
		Rewrite::Payload::Apply(Module, &Current, Context.Skip, Context.SkipUI)
	{
		match Effect {
			Rewrite::Program::Effect::Rewritten(Each) => {
				Current = std::borrow::Cow::Owned(Each);

				Applied = true;
			},

			Rewrite::Program::Effect::Satisfied => {
				Satisfied = true;
			},

			Rewrite::Program::Effect::Refused(Reason) => {
				Refused.push(Reason);
			},
		}
	}

	if !Context.Skip {
		if let Some(Effect) = Rewrite::Webview::Apply(Module, &Current) {
			match Effect {
				Rewrite::Webview::Effect::Rewritten(Each) => {
					Current = std::borrow::Cow::Owned(Each);

					Applied = true;
				},

				Rewrite::Webview::Effect::Satisfied => {
					Satisfied = true;
				},

				Rewrite::Webview::Effect::Refused(Reason) => {
					Refused.push(Reason);
				},
			}
		}

		if let Some(Next) = Rewrite::Product::Apply(&Current) {
			Current = std::borrow::Cow::Owned(Next);

			Applied = true;
		}

		if let Some(Effect) = Rewrite::Terminal::Apply(Module, &Current) {
			match Effect {
				Rewrite::Terminal::Effect::Rewritten(Each) => {
					Current = std::borrow::Cow::Owned(Each);

					Applied = true;
				},

				Rewrite::Terminal::Effect::Satisfied => {
					Satisfied = true;
				},

				Rewrite::Terminal::Effect::Refused(Reason) => {
					Refused.push(Reason);
				},
			}
		}

		if crate::Expose::Owns(Module) {
			match crate::Expose::Fn(&Current, Module) {
				crate::Expose::Outcome::Rewritten(Each) => {
					Current = std::borrow::Cow::Owned(Each);

					Applied = true;
				},

				crate::Expose::Outcome::Unchanged => {
					Satisfied = true;
				},
			}
		}
	}

	match Context.Bundled {
		false => {
			match Strip::CSS(&Current, Module) {
				Ok(Some(Each)) => {
					Current = std::borrow::Cow::Owned(Each);

					Applied = true;
				},

				Ok(None) => {},

				Err(Each) => {
					Refused.push(Each.join("; "));
				},
			}
		},

		// A bundled product keeps its static imports: the bundler needs the
		// graph to extract CSS and deduplicate chunks.
		true => {},
	}

	match Strip::SourceMap(&Current, Context.MapExists) {
		Some(Each) => {
			Current = std::borrow::Cow::Owned(Each);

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
			Current = std::borrow::Cow::Owned(Each);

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
				Current = std::borrow::Cow::Owned(Each);

				Applied = true;
			},

			Ok(StaticBlock::Outcome::AlreadyPresent) => {
				Satisfied = true;
			},

			Ok(StaticBlock::Outcome::Absent) => {},

			Err(Each) => {
				Refused.push(Each.join("; "));
			},
		}
	}

	if Current.contains("WorkerMain") || Current.contains("Iframe.html") {
		match Rewrite::Worker::Fn(&Current, Module) {
			Ok(Outcome) => {
				State(
					Outcome,
					None,
					&mut Current,
					&mut Applied,
					&mut Satisfied,
					&mut Refused,
				);
			},

			Err(Each) => {
				Refused.push(Each.join("; "));
			},
		}
	}

	match Applied {
		// Keep the text earlier passes produced even when a later pass refused:
		// a refusal is per operation, not fatal to the whole module.
		true => Outcome::Realized(Current.into_owned()),

		false => {
			match Refused.is_empty() {
				false => Outcome::Refused(Refused.join("; ")),

				true => {
					match Satisfied {
						true => Outcome::Unchanged,

						false => Outcome::NotOwned,
					}
				},
			}
		},
	}
}

/// Apply one `Rewrite::Outcome` to the compose state.
///
/// `Absent` is the refusal text for a missing anchor, or `None` when the
/// caller treats absence as a silent no-op (the worker URL rewrite).
fn State(
	Outcome:Rewrite::Outcome,

	Absent:Option<&str>,

	Current:&mut std::borrow::Cow<'_, str>,

	Applied:&mut bool,

	Satisfied:&mut bool,

	Refused:&mut Vec<String>,
) {
	match Outcome {
		Rewrite::Outcome::Rewritten(Each) => {
			*Current = std::borrow::Cow::Owned(Each);

			*Applied = true;
		},

		Rewrite::Outcome::AlreadyPresent => {
			*Satisfied = true;
		},

		Rewrite::Outcome::Absent => {
			if let Some(Text) = Absent {
				Refused.push(Text.to_string());
			}
		},
	}
}
