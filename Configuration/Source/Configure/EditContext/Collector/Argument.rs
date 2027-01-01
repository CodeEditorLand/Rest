//! # Configure::EditContext::Collector::Argument: record one default argument
//!
//! ## Contract
//!
//! - `Argument(&mut self, &NewExpression)`: records the default argument when
//!   the option name matches.
//!
//! ## Limits
//!
//! - Only a string-literal option name is recognised; a missing default or
//!   slice failure is skipped.

impl<'a> Collector<'a> {
	/// Record the default argument when the option name matches.
	pub(super) fn Argument(&mut self, Node: &NewExpression) {
		let Arguments = &Node.arguments;

		match match Arguments.get(1) {
			Some(Argument::StringLiteral(Each)) => Each.value.as_str(),

			_ => None,
		} {
			Some(Each) => {
				match Each == self.Property {
					true => {},

					false => {
						return;
					},
				}
			},

			None => {
				return;
			},
		}

		let Default = R!(Take_Some_Or(Arguments.get(2), Each, {
			return;
		}));

		let Span = Default.span();

		let Start = Span.start as usize;

		let End = Span.end as usize;

		let Expected = match self.Text.get(Start..End) {
			Some(Each) => Each.to_string(),

			None => {
				return;
			},
		};

		self.Found.push(Edit { End, Expected, Start });
	}
}

use Syntactic::TypeScript::Oxc::{
	Ast::ast::{Argument, NewExpression},
	GetSpan,
};

use super::{
	super::Edit::EditContextEdit as Edit,
	EditContextCollectorRow as Collector,
};
