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
use oxc_ast::ast::ArrayPatternElement;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Expression;
use oxc_ast::ast::ExpressionStatement;
use oxc_ast::ast::MemberExpression;
use oxc_ast::ast::NewExpression;
use oxc_ast::ast::ObjectPattern;
use oxc_ast::ast::VariableDeclaration;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_span::SourceType;

use crate::Patch;
use crate::Rewrite::Shapes::Program::Contract::Outcome::Enum as Outcome;
use super::Enum;
