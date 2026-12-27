//! # Fact::Analysis::Match::Extract::Key: the key and its start offset
//!
//! ## Contract
//!
//! - Declares the key-spelling leaves: `Spelling` (an `Arg` split into index
//!   and property), `Property` (the object properties named `Wanted`) and
//!   `Identifier` (the identifier at the key position).
//! - `Fn(<Text>, &CallExpression, <Arg>, <Value>, &BBTreeMap) ->
//!   Option<(String, u32)>`: the key and its source start for an `index` or
//!   `index.property` spelling, with the `Const` and `Text` value forms.
//! - `MUST` resolve an `index` spelling through `Argument::Value`, answering
//!   the call's own span start (mechanism: `Argument::Value::Fn`).
//! - Refuses a missing property or an unresolvable value with `None`
//!   (mechanism: `Option`/`match`), and tries every property named `Wanted` in
//!   declaration order (mechanism: `Property::Fn`).
//!
//! ## Limits
//!
//! - No general constant evaluation: values resolve from string literals, the
//!   supplied `Consts` table and, in the `Text` form, raw source text.
//! - `Value` forms other than `Const` and `Text` answer `None` for an
//!   identifier value.

pub mod Identifier;

pub mod Property;

pub mod Spelling;

/// The key and its start offset for one `Arg` spelling, with the `Const` and
/// `Text` value forms.
pub fn Fn(
	Text:&str,

	Call:&CallExpression<'_>,

	Arg:&str,

	Value:&str,

	Consts:&bbtree::unsync::BBTreeMap<String, String>,
) -> Option<(String, u32)> {
	let (Index, Prop) = Spelling::Fn(Arg);

	match Prop {
		None => {
			super::Argument::Value::Fn(Text, Call, Index, Consts)
				.map(|Key| (Key, Call.span.start))
		},

		Some(Wanted) => {
			for Prop_One in Property::Fn(Call, Index, Wanted) {
				match &Prop_One.value {
					Expression::StringLiteral(Lit) => {
						match Lit.value.as_str() {
							Some(Key) => {
								return Some((
									Key.to_string(),
									Prop_One.span.start,
								));
							},

							None => {},
						}
					},

					Expression::Identifier(Ident) if Value == "Const" => {
						match Consts.get(Ident.name.as_str()) {
							Some(Key) => {
								return Some((
									Key.clone(),
									Prop_One.span.start,
								));
							},

							None => {},
						}
					},

					Other if Value == "Text" => {
						let Span = Other.span();

						let Start = (Span.start as usize).min(Text.len());

						let End =
							(Span.end as usize).min(Text.len()).max(Start);

						return Some((
							Text[Start..End].trim().to_string(),
							Prop_One.span.start,
						));
					},

					_ => {},
				}
			}

			None
		},
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{CallExpression, Expression};
use Syntactic::TypeScript::Oxc::GetSpan;
