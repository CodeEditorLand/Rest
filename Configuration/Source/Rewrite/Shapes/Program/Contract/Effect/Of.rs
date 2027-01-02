//! # Rewrite::Shapes::Program::Contract::Effect::Of: classify one rewrite outcome as `Rewritten`, `Satisfied` or `Refused`

impl ContractEffectEnum {
	/// Map one outcome to the effect its caller acts on.
	pub(crate) fn Of(Name: &str, Outcome: Outcome) -> Self {
		match Outcome {
			Outcome::Rewritten(Each) => ContractEffectEnum::Rewritten(Each),

			Outcome::AlreadyPresent => ContractEffectEnum::Satisfied,

			Outcome::Absent(Each) => {
				ContractEffectEnum::Refused(format!(
					"the {Name} shape `{Each}` was not found"
				))
			},

			Outcome::Ambiguous(Each, Count) => {
				ContractEffectEnum::Refused(format!(
					"the {Name} shape `{Each}` occurs {Count} times"
				))
			},

			Outcome::Refused(Cause) => {
				ContractEffectEnum::Refused(format!(
					"the {Name} programs refused: {Cause}"
				))
			},
		}
	}
}

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{
				ArrayPatternElement,
				BindingPattern,
				CallExpression,
				Expression,
				ExpressionStatement,
				MemberExpression,
				NewExpression,
				ObjectPattern,
				VariableDeclaration,
			},
			SourceType,
		},
		Traverse::{Visit, walk},
	},
};

use crate::Rewrite::Shapes::Program::Contract::Outcome::ContractOutcomeEnumType as Outcome;
use super::ContractEffectEnum;
