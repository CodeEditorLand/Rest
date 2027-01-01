//! # NLS::Replace::Format::Static_Argument: one literal trailing argument
//!
//! ## Contract
//!
//! - `Fn(<Argument>) -> Option<String>`: the string `_format` substitutes for
//!   one literal trailing argument (string, numeric, boolean, `null`,
//!   `undefined`, or a signed numeric literal), or `None` when the argument
//!   must be formatted at run time.
//!
//! ## Limits
//!
//! - Only the listed literal forms are recognised.

/// The string `_format` substitutes for one literal trailing argument, or
/// `None` when the argument is not a literal and must be formatted at run
/// time.
pub(crate) fn Fn(Argument: &Argument) -> Option<String> {
	match Argument {
		Argument::StringLiteral(Each) => {
			Each.value.as_str().map(str::to_string)
		},

		Argument::NumericLiteral(Each) => Number_Text::Fn(Each.value),

		Argument::BooleanLiteral(Each) => Some(Each.value.to_string()),

		Argument::NullLiteral(_) => Some("null".to_string()),

		Argument::Identifier(Each) => {
			match Each.name.as_str() {
				"undefined" => Some("undefined".to_string()),

				_ => None,
			}
		},

		Argument::UnaryExpression(Each) => {
			match Each.operator {
				UnaryOperator::UnaryNegation => {
					match &Each.argument {
						Expression::NumericLiteral(Lit) => {
							Number_Text::Fn(-Lit.value)
						},

						_ => None,
					}
				},

				UnaryOperator::UnaryPlus => {
					match &Each.argument {
						Expression::NumericLiteral(Lit) => {
							Number_Text::Fn(Lit.value)
						},

						_ => None,
					}
				},

				_ => None,
			}
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Argument,
	Expression,
	UnaryOperator,
};

use super::Number_Text;
