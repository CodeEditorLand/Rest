//! # NLS::Replace::Rewrite::Collector::Replacement: one call's replacement
//!
//! ## Contract
//!
//! - `Replacement(&self, <Call>) -> Option<String>`: the replacement for one
//!   call, or `None` when the call is not ours or its key is not in the
//!   bundle.
//! - `MUST` format literal trailing arguments at build time and fall back to
//!   the self-contained inline formatter for non-literal ones.
//!
//! ## Limits
//!
//! - A second argument that is not a string literal may have effects and is
//!   left unchanged; a `localize2` call without a string-literal default is
//!   left unchanged.

use oxc_ast::ast::{Argument, CallExpression};
use oxc_span::GetSpan;

use super::Struct;
use crate::NLS::Extract::Parse::Callee;
use crate::NLS::Extract::Parse::Key_Of;
use crate::NLS::Replace::Contract::Format_One;
use crate::NLS::Replace::Contract::Format_Two;
use crate::NLS::Replace::Format::Escape;
use crate::NLS::Replace::Format::Format_Message;
use crate::NLS::Replace::Format::Static_Argument;

impl<'a> Struct<'a> {
	/// The replacement for one call, or `None` when the call is not ours.
	pub(crate) fn Replacement(&self, It:&CallExpression) -> Option<String> {
		let Name = Callee::Fn(&It.callee)?;

		let Is_Two = match Name.as_str() {
			"localize" => false,

			"localize2" => true,

			_ => return None,
		};

		let Key = Key_Of::Fn(It.arguments.first()?)?;

		let Value = self.Bundle.get(Key.As_str())?;

		// A second argument that is not a string literal may have effects, and
		// a `localize2` call needs its original message; leave both unchanged.
		let Message = match It.arguments.get(1) {
			Some(Argument::StringLiteral(Each)) => {
				Each.value.as_str().map(str::to_string)
			},

			Some(_) => return None,

			None => None,
		};

		if Is_Two && Message.is_none() {
			return None;
		}

		let Trailing:&[Argument] = It.arguments.get(2..).unwrap_or(&[]);

		let Args_Text = Trailing
			.iter()
			.map(|Each| {
				let Span = Each.span();

				&self.Source[Span.start as usize..Span.end as usize]
			})
			.collect::<Vec<_>>()
			.join(", ");

		let Static = match Trailing.is_empty() {
			true => Some(Vec::new()),

			false => {
				let mut Values:Vec<String> = Vec::new();

				let mut All = true;

				for Each in Trailing {
					match Static_Argument::Fn(Each) {
						Some(Text) => Values.push(Text),

						None => {
							All = false;

							break;
						},
					}
				}

				match All {
					true => Some(Values),

					false => None,
				}
			},
		};

		match Is_Two {
			true => {
				let Original = Message?;

				match (&Static, Trailing.is_empty()) {
					(Some(_), true) => {
						Some(format!(
							"{{ value: '{}', original: '{}' }}",
							Escape::Fn(Value),
							Escape::Fn(&Original)
						))
					},

					(Some(Args), false) => {
						let Formatted_Value = Format_Message::Fn(Value, Args);

						let Formatted_Original =
							Format_Message::Fn(&Original, Args);

						Some(format!(
							"{{ value: '{}', original: '{}' }}",
							Escape::Fn(&Formatted_Value),
							Escape::Fn(&Formatted_Original)
						))
					},

					(None, _) => {
						Some(format!(
							"{FORMAT_TWO}('{}','{}',[{}])",
							Escape::Fn(Value),
							Escape::Fn(&Original),
							Args_Text,
							FORMAT_TWO = Format_Two::Const
						))
					},
				}
			},

			false => {
				match (&Static, Trailing.is_empty()) {
					(Some(_), true) => {
						Some(format!("'{}'", Escape::Fn(Value)))
					},

					(Some(Args), false) => {
						let Formatted = Format_Message::Fn(Value, Args);

						Some(format!("'{}'", Escape::Fn(&Formatted)))
					},

					(None, _) => {
						Some(format!(
							"{FORMAT_ONE}('{}',[{}])",
							Escape::Fn(Value),
							Args_Text,
							FORMAT_ONE = Format_One::Const
						))
					},
				}
			},
		}
	}
}
