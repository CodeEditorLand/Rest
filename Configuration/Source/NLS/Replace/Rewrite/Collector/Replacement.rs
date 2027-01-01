//! # NLS::Replace::Rewrite::Collector::Replacement: one call's replacement
//!
//! ## Contract
//!
//! - `Replacement(&self, <Call>) -> Option<String>`: the replacement for one
//!   call, or `None` when the call is not ours or its key is not in the bundle.
//! - `MUST` format literal trailing arguments at build time and fall back to
//!   the self-contained inline formatter for non-literal ones.
//!
//! ## Limits
//!
//! - A second argument that is not a string literal may have effects and is
//!   left unchanged; a `localize2` call without a string-literal default is
//!   left unchanged.
//! - A nested `localize`/`localize2` call in a trailing argument is rewritten
//!   recursively before the argument text is embedded in the outer call's
//!   replacement.

impl<'a> RewriteCollectorRow<'a> {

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

		// A trailing argument can itself be a localization call: rewrite it
		// with the same bundle before its text is embedded in this call's
		// replacement, so the emitted expression never refers to the loader's
		// `localize` that an inlined build does not ship. The argument list is
		// wrapped as array elements so a spread argument, an object literal or
		// a comma sequence parses as expressions rather than as statements.
		let Args_Text = match Trailing.is_empty() {
			true => Args_Text,

			false => {
				let Wrapped = format!("[{Args_Text}]");

				Rewrite(&Wrapped, self.Bundle)
					.strip_prefix('[')
					.and_then(|Rest| Rest.strip_suffix(']'))
					.map(str::to_string)
					.unwrap_or(Args_Text)
			},
		};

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
							"{{ value: {}, original: {} }}",

							Literal(Value),

							Literal(&Original)
						))
					},

					(Some(Args), false) => {
						Some(format!(
							"{{ value: {}, original: {} }}",

							Literal(&Format_Message::Fn(Value, Args)),

							Literal(&Format_Message::Fn(&Original, Args))
						))
					},

					(None, _) => {
						Some(format!(
							"{FORMAT_TWO}({},{},[{}])",

							Literal(Value),

							Literal(&Original),

							Args_Text,

							FORMAT_TWO = Format_Two::Const
						))
					},
				}
			},

			false => {
				match (&Static, Trailing.is_empty()) {
					(Some(_), true) => Some(Literal(Value)),

					(Some(Args), false) => {
						Some(Literal(&Format_Message::Fn(Value, Args)))
					},

					(None, _) => {
						Some(format!(
							"{FORMAT_ONE}({},[{}])",

							Literal(Value),

							Args_Text,

							FORMAT_ONE = Format_One::Const
						))
					},
				}
			},
		}
	}
}

use Syntactic::TypeScript::Oxc::{
	Ast::ast::{Argument, CallExpression},
	GetSpan,
};

use super::RewriteCollectorRow;

use crate::NLS::{
	Extract::Parse::{Callee, Key_Of},
	Replace::{
		Contract::{Format_One, Format_Two},
		Format::{Format_Message, Static_Argument},
		Rewrite::Fn::Fn as Rewrite,
	},
};

/// One single-quoted JavaScript string literal rendered by the shared OXC
/// string emitter.
fn Literal(Value:&str) -> String {

	Syntactic::TypeScript::Emit::String::Quote::Fn(Value, true)
}
