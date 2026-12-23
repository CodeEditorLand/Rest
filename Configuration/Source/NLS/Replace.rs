//! # NLS::Replace: inline the translations a source asks for
//!
//! ## Contract
//!
//! - `Fn(Source: &str, Bundle: &BBTreeMap<String, String>) -> String`: parses
//!   `<Source>` as TypeScript and rewrites every `localize`/`localize2` call
//!   (bare or `nls.`) whose key is a string literal or an info object with a
//!   string-literal `key` property and whose key is in `<Bundle>`:
//!   - `localize` becomes the translated value;
//!   - `localize2` becomes `{ value: ..., original: ... }`, where `value` is
//!     the translated value and `original` is the call's default message;
//!   - trailing arguments format `{n}` placeholders the way `vs/nls`'s
//!     `_format` does: literal arguments (string, numeric, boolean, `null`,
//!     `undefined`) are formatted at build time, and a call with any other
//!     trailing argument is rewritten to a self-contained inline formatter that
//!     evaluates the arguments once at run time. `localize2` formats both
//!     `value` and `original` with the same arguments.
//! - `MUST` escape backslashes, single quotes and line terminators in a stored
//!   value, the original message and every formatted string so the emitted
//!   single-quoted literal parses (mechanism: `Escape`).
//! - Refuses a missing key as an empty string: returns the original match
//!   (mechanism: `match` on `Bundle.get`).
//! - Refuses a call that has a second argument which is not a string literal,
//!   and a `localize2` call without a string-literal default message, by
//!   leaving the call unchanged (mechanism: `match` on
//!   `Argument::StringLiteral`).
//! - `MUST` apply the replacements from the end of the source so earlier byte
//!   spans keep their offsets (mechanism: reverse-ordered `replace_range`).
//!
//! ## Limits
//!
//! - Parses `<Source>` as TypeScript and ignores parse diagnostics; it does not
//!   resolve keys built at run time or calls whose key or message is not a
//!   literal.
//! - A nested `localize` call inside an inlined call's arguments is left as
//!   written; the outer call is the one replaced.
//! - Does not reproduce the pseudo-localization arm of `_format`.
//! - Does not update source maps.
//! - A numeric literal argument whose magnitude JavaScript renders in exponent
//!   notation (`abs < 1e-6` or `abs >= 1e21`) is formatted by the run-time
//!   formatter rather than at build time.
//!
//! Because: an inlined build ships the strings instead of the loader, and an
//! unknown key must stay exactly as written; trailing arguments still need
//! `_format`'s placeholder substitution, and `localize2` returns the
//! `{ value, original }` shape the runtime expects, so replacing it with a bare
//! string would change its type.

use bbtree::unsync::BBTreeMap;
use oxc_allocator::Allocator;
use oxc_ast::ast::{Argument, CallExpression, Expression, UnaryOperator};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};

use super::Extract;

/// The self-contained formatter for one `localize` call with a non-literal
/// trailing argument.
const FORMAT_ONE:&str = "((m,a)=>a.length===0?m:m.replace(/\\{(\\d+)\\}/g,(x,r)=>{let v=a[+r];return typeof v==\"string\"?v:typeof v==\"number\"||typeof v==\"boolean\"||v==null?v+\"\":x}))";

/// The self-contained formatter for one `localize2` call with a non-literal
/// trailing argument.
const FORMAT_TWO:&str = "((m,o,a)=>{const f=s=>a.length===0?s:s.replace(/\\{(\\d+)\\}/g,(x,r)=>{let v=a[+r];return typeof v==\"string\"?v:typeof v==\"number\"||typeof v==\"boolean\"||v==null?v+\"\":x});return { value: f(m), original: f(o) }})";

/// Replace every known localization call with its translated value.
pub fn Fn(Source:&str, Bundle:&BBTreeMap<String, String>) -> String {
	let Allocator = Allocator::default();

	let Parsed = Parser::new(&Allocator, Source, SourceType::ts()).parse();

	let mut Collector = Collector { Source, Bundle, Hits:Vec::new() };

	Collector.visit_program(&Parsed.program);

	let mut Hits = Collector.Hits;

	Hits.sort_by_key(|Each| Each.Start);

	// Keep only the outermost replaced call: a replacement covers its whole
	// span, so an inner hit would be overwritten by the outer replacement.
	let mut Kept:Vec<Hit> = Vec::new();

	for Each in Hits {
		let Nested =
			Kept.last().map(|Last| Each.Start < Last.End).unwrap_or(false);

		if !Nested {
			Kept.push(Each);
		}
	}

	let mut Out = Source.to_string();

	for Each in Kept.iter().rev() {
		Out.replace_range(Each.Start..Each.End, &Each.Replacement);
	}

	Out
}

/// One replaced call span.
struct Hit {
	Start:usize,

	End:usize,

	Replacement:String,
}

/// Collects the calls whose key the bundle translates.
struct Collector<'a> {
	Source:&'a str,

	Bundle:&'a BBTreeMap<String, String>,

	Hits:Vec<Hit>,
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Some(Replacement) = self.Replacement(It) {
			self.Hits.push(Hit {
				Start:It.span.start as usize,

				End:It.span.end as usize,

				Replacement,
			});
		}

		walk::walk_call_expression(self, It);
	}
}

impl<'a> Collector<'a> {
	/// The replacement for one call, or `None` when the call is not ours.
	fn Replacement(&self, It:&CallExpression) -> Option<String> {
		let Name = Extract::Callee(&It.callee)?;

		let Is_Two = match Name.as_str() {
			"localize" => false,

			"localize2" => true,

			_ => return None,
		};

		let Key = Extract::Key_Of(It.arguments.first()?)?;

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
					match Static_Argument(Each) {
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
							Escape(Value),
							Escape(&Original)
						))
					},

					(Some(Args), false) => {
						let Formatted_Value = Format_Message(Value, Args);

						let Formatted_Original =
							Format_Message(&Original, Args);

						Some(format!(
							"{{ value: '{}', original: '{}' }}",
							Escape(&Formatted_Value),
							Escape(&Formatted_Original)
						))
					},

					(None, _) => {
						Some(format!(
							"{FORMAT_TWO}('{}','{}',[{}])",
							Escape(Value),
							Escape(&Original),
							Args_Text
						))
					},
				}
			},

			false => {
				match (&Static, Trailing.is_empty()) {
					(Some(_), true) => Some(format!("'{}'", Escape(Value))),

					(Some(Args), false) => {
						let Formatted = Format_Message(Value, Args);

						Some(format!("'{}'", Escape(&Formatted)))
					},

					(None, _) => {
						Some(format!(
							"{FORMAT_ONE}('{}',[{}])",
							Escape(Value),
							Args_Text
						))
					},
				}
			},
		}
	}
}

/// The `_format` result for literal trailing arguments.
fn Format_Message(Message:&str, Args:&[String]) -> String {
	if Args.is_empty() {
		return Message.to_string();
	}

	let mut Out = String::new();

	let mut Rest = Message;

	while let Some(Open) = Rest.find('{') {
		let After = &Rest[Open + 1..];

		let Digits =
			After.chars().take_while(|Each| Each.is_ascii_digit()).count();

		let Placeholder =
			Digits > 0 && After.as_bytes().get(Digits) == Some(&b'}');

		if Placeholder {
			Out.push_str(&Rest[..Open]);

			let Index = After[..Digits].parse::<usize>().ok();

			match Index.and_then(|Each| Args.get(Each)) {
				Some(Arg) => Out.push_str(Arg),

				None => Out.push_str("undefined"),
			}

			Rest = &After[Digits + 1..];
		} else {
			Out.push_str(&Rest[..=Open]);

			Rest = &Rest[Open + 1..];
		}
	}

	Out.push_str(Rest);

	Out
}

/// The string `_format` substitutes for one literal trailing argument, or
/// `None` when the argument is not a literal and must be formatted at run time.
fn Static_Argument(Argument:&Argument) -> Option<String> {
	match Argument {
		Argument::StringLiteral(Each) => {
			Each.value.as_str().map(str::to_string)
		},

		Argument::NumericLiteral(Each) => Number_Text(Each.value),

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
							Number_Text(-Lit.value)
						},

						_ => None,
					}
				},

				UnaryOperator::UnaryPlus => {
					match &Each.argument {
						Expression::NumericLiteral(Lit) => {
							Number_Text(Lit.value)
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

/// A number as JavaScript's `String(value)` renders it, when Rust's shortest
/// decimal rendering agrees; `None` for exponent-notation magnitudes, which
/// fall back to the run-time formatter.
fn Number_Text(Value:f64) -> Option<String> {
	if Value.is_nan() {
		return Some("NaN".to_string());
	}

	if Value.is_infinite() {
		return Some(
			match Value.is_sign_negative() {
				true => "-Infinity",

				false => "Infinity",
			}
			.to_string(),
		);
	}

	if Value == 0.0 {
		return Some("0".to_string());
	}

	let Abs = Value.abs();

	if Abs >= 1e21 || Abs < 1e-6 {
		return None;
	}

	Some(Value.to_string())
}

/// Escape a value for a single-quoted JavaScript string literal.
fn Escape(Value:&str) -> String {
	let mut Out = Hosted::Text::Builder::New();

	for Each in Value.chars() {
		match Each {
			'\\' => {
				Out.Text("\\\\");
			},

			'\'' => {
				Out.Text("\\'");
			},

			'\n' => {
				Out.Text("\\n");
			},

			'\r' => {
				Out.Text("\\r");
			},

			'\t' => {
				Out.Text("\\t");
			},

			'\u{2028}' => {
				Out.Text("\\u2028");
			},

			'\u{2029}' => {
				Out.Text("\\u2029");
			},

			_ => {
				Out.Char(Each);
			},
		}
	}

	Out.Finish()
}
