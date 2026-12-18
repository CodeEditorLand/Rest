//! # Facts::Match::Extract: the key, its line and its object properties
//!
//! ## What this is
//!
//! The text half of one call match: the string literal at an argument index
//! (`Arg_String`), the key and source start of `index` or `index.property`
//! (`Key_Of`, including the `Const`/`Text` value forms), the object-literal
//! properties `(name, text)` (`Props_Of`), and the 1-based line of a byte
//! offset (`Line_Of`).
//!
//! ## Why it exists
//!
//! One matcher serves every declared `FactKind`; what differs between kinds is
//! where the key sits and how its value is spelled. Keeping the extraction
//! beside the matcher, in its own module, means a new `Arg`/`Value` form is
//! one arm here rather than another visitor.
//!
//! ## What it refuses
//!
//! - A missing or non-string argument: `None`, never a guess.
//! - An offset past the source: clamped to the text length (`Line_Of`), never a
//!   panic.
//! - A property without a static identifier key: skipped.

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

/// The key and its source start for one call argument. `Arg` is either an
/// index (`0`) or `index.property` (`0.extensionPoint`): the string literal of
/// that object property, at the property's span.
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

		let Name = match &Prop_One.key {
			PropertyKey::StaticIdentifier(Ident) => Ident.name.as_str(),

			_ => continue,
		};

		let Value = match &Prop_One.value {
			Expression::StringLiteral(Lit) => {
				R!(Lit.value.as_str() |> Map(str::to_string) |> Default)
			},

			Other => {
				let Span = Other.span();

				let Start = (Span.start as usize).min(Text.len());

				let End = (Span.end as usize).min(Text.len()).max(Start);

				Text[Start..End].trim().to_string()
			},
		};

		Out.push((Name.to_string(), Value));
	}

	Out
}

/// The key and its start offset for one `Arg` spelling, with the `Const` and
/// `Text` value forms.
pub fn Key_Of(
	Text:&str,

	Call:&CallExpression<'_>,

	Arg:&str,

	Value:&str,

	Consts:&std::collections::HashMap<String, String>,
) -> Option<(String, u32)> {
	let (Index, Prop) = match Arg.split_once('.') {
		Some((Index, Prop)) => {
			(Index.parse::<usize>().unwrap_or(0), Some(Prop))
		},

		None => (Arg.parse::<usize>().unwrap_or(0), None),
	};

	match Prop {
		None => {
			match Arg_String(Call, Index) {
				Some(Key) => Some((Key, Call.span.start)),

				None => {
					match Call.arguments.get(Index) {
						Some(Argument::Identifier(Ident)) => {
							Consts
								.get(Ident.name.as_str())
								.map(|Key| (Key.clone(), Call.span.start))
						},

						Some(Argument::StaticMemberExpression(Member)) => {
							let Span = Member.object.span();

							let Start = (Span.start as usize).min(Text.len());

							let End = (Span.end as usize).min(Text.len());

							let Object = Text[Start..End].trim();

							Consts
								.get(&format!(
									"{Object}.{}",
									Member.property.name.as_str()
								))
								.map(|Key| (Key.clone(), Call.span.start))
						},

						_ => None,
					}
				},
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

				let Name = match &Prop_One.key {
					PropertyKey::StaticIdentifier(Ident) => Ident.name.as_str(),

					_ => continue,
				};

				if Name != Wanted {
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
