//! # NLS::Extract::Parse::Literal: the value of a string-literal argument
//!
//! ## Contract
//!
//! - `Fn(&Argument) -> Option<String>`: the value of a string-literal argument,
//!   or `None` for any other argument.
//!
//! ## Limits
//!
//! - Only `Argument::StringLiteral` is recognised.

/// The value of a string-literal argument.
pub(crate) fn Fn(Argument:&Argument) -> Option<String> {

	match Argument {
		Argument::StringLiteral(Each) => {
			Each.value.as_str().map(|Each| Each.to_string())
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Argument;
