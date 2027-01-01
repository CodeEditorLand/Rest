//! # Realize::Replacing: the operations that replace the module rather than edit it

/// The operations that replace the module rather than edit it.
pub(super) fn Fn(
	Module: &str,

	Text: &str,

	Context: &Context,
) -> Option<Outcome> {
	match Disable::Fn::Fn(Context.Disable, Module, Text) {
		Disable::Outcome::DisableOutcomeEnum::Disabled(Each) => {
			return Some(Outcome::Realized(Each));
		},

		Disable::Outcome::DisableOutcomeEnum::AlreadyDisabled => {
			return Some(Outcome::Unchanged);
		},

		Disable::Outcome::DisableOutcomeEnum::NotOwned => {},
	}

	let Owned_Chosen;

	match Substitute::Select::Fn(
		{
			let Eliminated:&[Substitute::Type::Substitution::TypeSubstitution] =
				if Context.Services.is_empty() {
					Context.Contracts
				} else {
					Owned_Chosen = Substitute::Select::ForServices::Fn(
						Context.Contracts,

						Context.Services,
					);

					&Owned_Chosen
				};

			Eliminated
		},
		Module,
	) {
		Substitute::Select::Selection::SelectSelectionEnum::One(Each) => {
			return Some(match Substitute::Materialize::Fn(Each) {
				Substitute::Type::Materialization::TypeMaterialization::Ok {
					Source, ..
				} => Outcome::Realized(Source),

				Substitute::Type::Materialization::TypeMaterialization::Refused { Reason } => {
					Outcome::Refused(Reason)
				},
			});
		},

		Substitute::Select::Selection::SelectSelectionEnum::Ambiguous {
			Identities,
		} => {
			return Some(Outcome::Refused(format!(
				"more than one contract owns this module: {}",
				Identities.join(", ")
			)));
		},

		Substitute::Select::Selection::SelectSelectionEnum::None => {},
	}

	match Sequential::Selected::Fn(
		Context.Sequential,
		Module,
		Text,
		Context.Bundled,
	) {
		Some(Result) => {
			return Some(match Result {
				Ok(Sequential::Outcome::SequentialOutcomeEnum::Rewritten(
					Each,
				)) => Outcome::Realized(Each),

				Ok(Sequential::Outcome::SequentialOutcomeEnum::Unchanged) => {
					Outcome::Unchanged
				},

				Ok(Sequential::Outcome::SequentialOutcomeEnum::Refused(
					Reason,
				)) => Outcome::Refused(Reason),

				Err(Each) => Outcome::Refused(Each.join("; ")),
			});
		},

		None => {},
	}

	match Rewrite::Resource::Loader::Owns::Fn(Module) {
		true => {
			let Loaded = match Rewrite::Resource::Loader::Fn(Text, Module) {
				Ok(Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(Each)) => Each,

				Ok(Rewrite::Contract::Outcome::ContractOutcomeEnumType::AlreadyPresent) => {
					Text.to_string()
				},

				Ok(Rewrite::Contract::Outcome::ContractOutcomeEnumType::Absent) => {
					return Some(Outcome::Refused(
						"the loader base URL construction was not found"
							.to_string(),
					));
				},

				Err(Each) => {
					return Some(Outcome::Refused(Each.join("; ")));
				},
			};

			let Booted = match Rewrite::Shapes::Program::Boot::Apply_Boot::Fn(
				&Loaded,
			) {
				Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum::Rewritten(
					Each,
				) => Some(Each),

				Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum::Satisfied => {
					None
				},

				Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum::Refused(
					Reason,
				) => {
					return Some(Outcome::Refused(Reason));
				},
			};

			let After_Boot = Booted.as_deref().unwrap_or(&Loaded);

			return Some(
				match Rewrite::Shapes::Payload::Apply::Apply::Fn(
					Module,

					After_Boot,

					Context.Skip,

					Context.SkipUI,
				) {
					Some(Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum::Rewritten(Each)) => {
						Outcome::Realized(Each)
					},

					Some(Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum::Satisfied) => {
						match Booted {
							Some(Each) => Outcome::Realized(Each),

							None => Outcome::Unchanged,
						}
					},

					Some(Rewrite::Shapes::Program::Contract::Effect::ContractEffectEnum::Refused(Reason)) => {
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

use crate::{Disable, Rewrite, Sequential, Substitute};
use super::{
	Context::RealizeContextRow as Context,
	Outcome::RealizeOutcomeEnum as Outcome,
};
