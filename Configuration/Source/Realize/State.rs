//! # Realize::State: apply one Rewrite::Contract::Outcome::RealizeOutcomeEnum to the compose state

/// Apply one `Rewrite::Contract::Outcome::RealizeOutcomeEnum` to the compose
/// state.
///
/// `Absent` is the refusal text for a missing anchor, or `None` when the
/// caller treats absence as a silent no-op (the worker URL rewrite).
pub(super) fn Fn(
	Outcome: Rewrite::Contract::Outcome::ContractOutcomeEnumType,

	Absent: Option<&str>,

	Current: &mut std::borrow::Cow<'_, str>,

	Applied: &mut bool,

	Satisfied: &mut bool,

	Refused: &mut Vec<String>,
) {
	match Outcome {
		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Rewritten(
			Each,
		) => {
			*Current = std::borrow::Cow::Owned(Each);

			*Applied = true;
		},

		Rewrite::Contract::Outcome::ContractOutcomeEnumType::AlreadyPresent => {
			*Satisfied = true;
		},

		Rewrite::Contract::Outcome::ContractOutcomeEnumType::Absent => {
			if let Some(Text) = Absent {
				Refused.push(Text.to_string());
			}
		},
	}
}

use crate::Rewrite;
