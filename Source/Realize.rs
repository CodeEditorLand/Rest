//! # Realize: one module through every moved family, in one order
//!
//! ## What this is
//!
//! The single entry point the moved families are applied through. For one
//! module path and its text it asks, in order: is the module disabled, is it
//! substituted, does it carry a CSS import, does it carry a dangling source-map
//! comment, are its package paths one segment too deep, does it start the
//! workbench. The first family that owns the module answers.
//!
//! ## Why it exists
//!
//! Each family has a test and no caller, which is the same position Output was
//! in before its pipeline existed: mechanisms that work and are never run. One
//! dispatcher makes the order explicit and testable, and it is the place a
//! later `Plan` will schedule from.
//!
//! ## What it refuses
//!
//! - A second owner: the families are disjoint by construction, and a module
//!   that two families claim is a specification error rather than a merge.
//! - A silent skip: `NotOwned` is an answer, and a family that owns the module
//!   but cannot realise it returns `Refused` with the reason.
//! - A guessed map sibling: `SourceMap` needs `MapExists`, which the caller
//!   establishes from the filesystem, not from the text.
//!
//! Implementation detail: the order below is the order the families must
//! observe - disabling first, because a disabled module's body is not analysed;
//! substitution before the text passes, because a substituted module has no
//! upstream body left to edit.

use crate::{Disable, Inject, Replace, Strip, Substitute};

/// What the caller knows that the text does not carry.
pub struct Context<'a> {
	/// The substitution contracts this product selected.
	pub Contracts:&'a [Substitute::Type::Substitution],

	/// Whether the sibling `.map` exists for this module.
	pub MapExists:bool,
}

/// What one module became.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
	/// The module's new text.
	Realized(String),

	/// No family owns the module.
	NotOwned,

	/// A family owns the module and could not realise it.
	Refused(String),
}

/// Realise one module through the moved families.
pub fn Fn(Module:&str, Text:&str, Context:&Context) -> Outcome {
	match Disable::Fn(Module, Text) {
		Disable::Outcome::Disabled(Each) => {
			return Outcome::Realized(Each);
		},

		Disable::Outcome::AlreadyDisabled => {
			return Outcome::NotOwned;
		},

		Disable::Outcome::NotOwned => {},
	}

	match Substitute::Select::Fn(Context.Contracts, Module) {
		Substitute::Select::Selection::One(Each) => {
			return match Substitute::Materialize::Fn(Each) {
				Substitute::Type::Materialization::Ok { Source, .. } => {
					Outcome::Realized(Source)
				},

				Substitute::Type::Materialization::Refused { Reason } => {
					Outcome::Refused(Reason)
				},
			};
		},

		Substitute::Select::Selection::Ambiguous { Identities } => {
			return Outcome::Refused(format!(
				"more than one contract owns this module: {}",
				Identities.join(", ")
			));
		},

		Substitute::Select::Selection::None => {},
	}

	match Strip::Css(Text, Module) {
		Ok(Some(Each)) => {
			return Outcome::Realized(Each);
		},

		Ok(None) => {},

		Err(Each) => {
			return Outcome::Refused(Each.join("; "));
		},
	}

	match Strip::SourceMap(Text, Context.MapExists) {
		Some(Each) => {
			return Outcome::Realized(Each);
		},

		None => {},
	}

	match Replace::Fn(
		Text,
		&Replace::NodeModules(),
		Some(Replace::NodeModulesMarker),
	) {
		Replace::Outcome::Changed { Text: Each, .. } => {
			return Outcome::Realized(Each);
		},

		Replace::Outcome::Unchanged | Replace::Outcome::Absent(_) => {},
	}

	match Inject::IsWorkbench(Module) {
		true => {
			return Outcome::Refused(
				"the workbench payload is selected by the product, not by \
				 this dispatcher"
					.to_string(),
			);
		},

		false => {},
	}

	Outcome::NotOwned
}
