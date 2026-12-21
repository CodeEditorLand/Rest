//! # Fact::Match::Extract: the key, its line and its object properties
//!
//! ## Contract
//!
//! - `Line_Of(&str, <Start>) -> u32`: the 1-based line of a byte offset,
//!   clamped to the text length.
//! - `Arg_String(&CallExpression, <Index>) -> Option<String>`: the string
//!   literal at one argument index.
//! - `Props_Of(&str, &CallExpression, <Index>) -> Vec<(String, String)>`: the
//!   object-literal properties at one argument as `(name, text)`, using the
//!   string value or the expression source text.
//! - `Key_Of(&str, &CallExpression, <Arg>, <Value>, &BBTreeMap) ->
//!   Option<(String, u32)>`: the key and its source start for an index or
//!   `index.property` argument, with the `Const` and `Text` value forms.
//! - `Arg_Value(&str, &CallExpression, <Index>, &BBTreeMap) -> Option<String>`:
//!   one argument resolved as a string literal, an identifier through `Consts`
//!   or a static member `Object.Property` through `Consts`.
//! - `Key_Ident(&CallExpression, <Arg>) -> Option<String>`: the identifier
//!   written at the key position (for a `index.property` argument, the property
//!   value), so the matcher can recognise a helper parameter.
//! - Refuses a missing argument or unresolvable key with `None` (mechanism:
//!   `Option`/`match`), and skips a property without a static identifier key
//!   (mechanism: `continue`).
//!
//! ## Limits
//!
//! - Only static identifier property keys are recognised; computed keys are
//!   skipped.
//! - No general constant evaluation: keys resolve only from string literals,
//!   the supplied `Consts` table and, in the `Text` form, raw source text.
//! - `Key_Ident` reads only an `Identifier` at the key position; a parameter
//!   forwarded through an expression, destructuring or a call is not
//!   recognised.
//!
//! Because: one matcher serves every declared `FactKind`, so the differing key
//! spellings live here as arms rather than as more visitors.

use oxc_ast::ast::{
	Argument,
	CallExpression,
	Expression,
	ObjectPropertyKind,
	PropertyKey,
};
use oxc_span::GetSpan;

/// The 1-based line of a byte offset in `Text`.
pub fn Line_Of(Text:&str, Start:u32) -> u32 {
	let At = (Start as usize).min(Text.len());

	Text[..At].bytes().filter(|Each| *Each == b'\n').count() as u32 + 1
}

/// The string literal at one argument index of a call.
pub fn Arg_String(Call:&CallExpression<'_>, Index:usize) -> Option<String> {
	match Call.arguments.get(Index) {
		Some(Argument::StringLiteral(One)) => {
			One.value.as_str().map(str::to_string)
		},

		_ => None,
	}
}

/// The object-literal properties of one call argument as `(name, text)`.
///
/// A string literal value is used as its string text; any other value uses the
/// trimmed source text of its span. Non-object arguments and non-static keys
/// are skipped.
pub fn Props_Of(
	Text:&str,

	Call:&CallExpression<'_>,

	Index:usize,
) -> Vec<(String, String)> {
	let mut Out:Vec<(String, String)> = Vec::new();

	let Some(Argument::ObjectExpression(Object)) = Call.arguments.get(Index)
	else {
		return Out;
	};

	for One in &Object.properties {
		let ObjectPropertyKind::ObjectProperty(Prop_One) = One else {
			continue;
		};

		Out.push((
			(match &Prop_One.key {
				PropertyKey::StaticIdentifier(Ident) => Ident.name.as_str(),

				_ => continue,
			})
			.to_string(),
			match &Prop_One.value {
				Expression::StringLiteral(Lit) => {
					R!(Lit.value.as_str() |> Map(str::to_string) |> Default)
				},

				Other => {
					let Span = Other.span();

					let Start = (Span.start as usize).min(Text.len());

					let End = (Span.end as usize).min(Text.len()).max(Start);

					Text[Start..End].trim().to_string()
				},
			},
		));
	}

	Out
}

/// One call argument resolved to a string key: a string literal, an identifier
/// through `Consts`, or a static member `Object.Property` through `Consts`.
pub fn Arg_Value(
	Text:&str,

	Call:&CallExpression<'_>,

	Index:usize,

	Consts:&bbtree::unsync::BBTreeMap<String, String>,
) -> Option<String> {
	match Call.arguments.get(Index) {
		Some(Argument::StringLiteral(One)) => {
			One.value.as_str().map(str::to_string)
		},

		Some(Argument::Identifier(Ident)) => {
			Consts.get(Ident.name.as_str()).cloned()
		},

		Some(Argument::StaticMemberExpression(Member)) => {
			let Span = Member.object.span();

			let Start = (Span.start as usize).min(Text.len());

			let End = (Span.end as usize).min(Text.len());

			let Object = Text[Start..End].trim();

			Consts
				.get(&format!("{Object}.{}", Member.property.name.as_str()))
				.cloned()
		},

		_ => None,
	}
}

/// The identifier written at the key position for one `Arg` spelling, so the
/// matcher can recognise a parameter of an enclosing helper function.
pub fn Key_Ident(Call:&CallExpression<'_>, Arg:&str) -> Option<String> {
	let (Index, Prop) = match Arg.split_once('.') {
		Some((Index, Prop)) => {
			(Index.parse::<usize>().unwrap_or(0), Some(Prop))
		},

		None => (Arg.parse::<usize>().unwrap_or(0), None),
	};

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
			let Some(Argument::ObjectExpression(Object)) =
				Call.arguments.get(Index)
			else {
				return None;
			};

			for One in &Object.properties {
				let ObjectPropertyKind::ObjectProperty(Prop_One) = One else {
					continue;
				};

				if (match &Prop_One.key {
					PropertyKey::StaticIdentifier(Ident) => Ident.name.as_str(),

					_ => continue,
				}) != Wanted
				{
					continue;
				}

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

/// The key and its start offset for one `Arg` spelling, with the `Const` and
/// `Text` value forms.
pub fn Key_Of(
	Text:&str,

	Call:&CallExpression<'_>,

	Arg:&str,

	Value:&str,

	Consts:&bbtree::unsync::BBTreeMap<String, String>,
) -> Option<(String, u32)> {
	let (Index, Prop) = match Arg.split_once('.') {
		Some((Index, Prop)) => {
			(Index.parse::<usize>().unwrap_or(0), Some(Prop))
		},

		None => (Arg.parse::<usize>().unwrap_or(0), None),
	};

	match Prop {
		None => {
			Arg_Value(Text, Call, Index, Consts)
				.map(|Key| (Key, Call.span.start))
		},

		Some(Wanted) => {
			let Some(Argument::ObjectExpression(Object)) =
				Call.arguments.get(Index)
			else {
				return None;
			};

			for One in &Object.properties {
				let ObjectPropertyKind::ObjectProperty(Prop_One) = One else {
					continue;
				};

				if (match &Prop_One.key {
					PropertyKey::StaticIdentifier(Ident) => Ident.name.as_str(),

					_ => continue,
				}) != Wanted
				{
					continue;
				}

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
