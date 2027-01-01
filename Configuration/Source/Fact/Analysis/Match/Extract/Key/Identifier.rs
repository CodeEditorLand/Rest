//! # Fact::Analysis::Match::Extract::Key::Identifier: the identifier at the key position
//!
//! ## Contract
//!
//! - `Fn(&CallExpression, <Arg>) -> Option<String>`: the identifier written at
//!   the key position of `<Arg>` (`index`), or at the named property of an
//!   `index.property` spelling.
//! - Refuses a non-identifier value or a missing property with `None`
//!   (mechanism: `Option`/`match`).
//!
//! ## Limits
//!
//! - Reads only an `Identifier`; a parameter forwarded through an expression,
//!   destructuring or a call is not recognised.
//! - Does not resolve the identifier through the constant table.

/// The identifier written at the key position for one `Arg` spelling.
pub fn Fn(Call: &CallExpression<'_>, Arg: &str) -> Option<String> {
	let (Index, Prop) = super::Spelling::Fn(Arg);

	match Prop {
		None => {
			match Call.arguments.get(Index) {
				Some(Argument::Identifier(Ident)) => {
					Some(Ident.name.to_string())
				},

				_ => None,
			}
		},

		Some(Wanted) => {
			for Prop_One in super::Property::Fn(Call, Index, Wanted) {
				return match &Prop_One.value {
					Expression::Identifier(Ident) => {
						Some(Ident.name.to_string())
					},

					_ => None,
				};
			}

			None
		},
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Argument,
	CallExpression,
	Expression,
};
