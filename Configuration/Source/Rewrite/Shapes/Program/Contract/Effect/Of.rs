//! # Rewrite::Shapes::Program::Contract::Effect::Of: Of

impl Enum {

	/// Map one outcome to the effect its caller acts on.
	pub(crate) fn Of(Name:&str, Outcome:Outcome) -> Self {
		match Outcome {
			Outcome::Rewritten(Each) => Enum::Rewritten(Each),

			Outcome::AlreadyPresent => Enum::Satisfied,

			Outcome::Absent(Each) => {
				Enum::Refused(format!(
					"the {Name} shape `{Each}` was not found"
				))
			},

			Outcome::Ambiguous(Each, Count) => {
				Enum::Refused(format!(
					"the {Name} shape `{Each}` occurs {Count} times"
				))
			},

			Outcome::Refused(Cause) => {
				Enum::Refused(format!("the {Name} programs refused: {Cause}"))
			},
		}
	}
}

use oxc_allocator::Allocator;

use oxc_ast::ast::{
	ArrayPatternElement,
	BindingPattern,
	CallExpression,
	Expression,
	ExpressionStatement,
	MemberExpression,
	NewExpression,
	ObjectPattern,
	VariableDeclaration,
};

use oxc_ast_visit::{Visit, walk};

use oxc_span::SourceType;

use crate::{
	Patch,
	Rewrite::Shapes::Program::Contract::Outcome::Enum as Outcome,
};

use super::Enum;
