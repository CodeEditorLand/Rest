//! # Configure::EditContext: flip a registered boolean option's default by name
//!
//! ## Contract
//!
//! - `Marker`: the text prepended to a rewritten module.
//! - `Property`: `editContext`, the option this operation flips.
//! - `Fn(<Text>, <FilePath>) -> Result<Option<String>, Vec<String>>`: flips the
//!   `editContext` default and prefixes diagnostics with `<FilePath>`.
//! - `Flip(<Text>, <Name>) -> Result<Option<String>, Vec<String>>`: finds the
//!   first `new EditorBooleanOption(<id>, '<Name>', <default>, ...)` and
//!   replaces the default argument with `false`, prepending `Marker`.
//! - `MUST NOT` rewrite twice: a module already containing `Marker` answers
//!   `Ok(None)` (mechanism: `Text.contains`).
//! - Refuses a registration whose name is absent or a default already `false`
//!   with `Ok(None)`, a non-boolean-literal default with `Err`, and parse or
//!   patch errors with `Err` (mechanism: `Result`/`match`).
//!
//! ## Limits
//!
//! - Only the first matching registration is flipped; later matches in the
//!   same text are left unchanged.
//! - Only a `new EditorBooleanOption(...)` whose second argument is a string
//!   literal is recognised.
//! - `Flip` has no path and parses the text as TypeScript
//!   (`SourceType::ts()`).
//!
//! Because: the option name is the stable part of the registration; selecting
//! on it survives an upstream id renumbering and reports a moved registration
//! as absent.
//!
//! Implementation detail: `Collector` and its `Visit` impl are used only by
//! `Flip`; they collect every `EditorBooleanOption` construction wherever it
//! sits and record the default argument's span.

use oxc_allocator::Allocator;
use oxc_ast::ast::{Argument, Expression, NewExpression};
use oxc_ast_visit::{Visit, walk::walk_new_expression};
use oxc_parser::Parser;
use oxc_span::GetSpan;

use crate::Patch;

/// The marker the rewritten module carries.
pub const Marker:&str = "/* __LAND_FORCE_TEXTAREA_INPUT__ */";

/// The option this operation knows how to flip.
pub const Property:&str = "editContext";

/// One replacement of a boolean default.
struct Edit {
	Start:usize,

	End:usize,

	Expected:String,
}

/// Collects the default argument of the named option registration.
struct Collector<'a> {
	Text:&'a str,

	Property:&'a str,

	Found:Vec<Edit>,
}

impl<'a, 'ast> Visit<'ast> for Collector<'a> {
	fn visit_new_expression(&mut self, Node:&NewExpression<'ast>) {
		let Named = match &Node.callee {
			Expression::Identifier(Each) => Each.name == "EditorBooleanOption",

			_ => false,
		};

		match Named {
			true => self.Argument(Node),

			false => {},
		}

		walk_new_expression(self, Node);
	}
}

impl<'a> Collector<'a> {
	/// Record the default argument when the option name matches.
	fn Argument(&mut self, Node:&NewExpression) {
		let Arguments = &Node.arguments;

		let Name = match Arguments.get(1) {
			Some(Argument::StringLiteral(Each)) => Each.value.as_str(),

			_ => None,
		};

		match Name {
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

/// Flip the option's default, or report that there is nothing to flip.
///
/// # Errors
///
/// Returns the parser or patch diagnostics, each prefixed with `FilePath`,
/// when the text cannot be parsed or patched.
pub fn Fn(Text:&str, FilePath:&str) -> Result<Option<String>, Vec<String>> {
	Flip(Text, Property).map_err(|Each| {
		Each.into_iter()
			.map(|Message| format!("{}: {}", FilePath, Message))
			.collect()
	})
}

/// Flip the default of one named property.
///
/// # Errors
///
/// Returns the parser or patch diagnostics when the text cannot be parsed or
/// patched, or one message when the default is not a boolean literal.
pub fn Flip(
	Text:&str,

	Name:&'static str,
) -> Result<Option<String>, Vec<String>> {
	match Text.contains(Marker) {
		true => {
			return Ok(None);
		},

		false => {},
	}

	let Allocator = Allocator::default();

	// `Flip` patches a TypeScript configuration by construction and is given no
	// path, so `ts()` is a fact about its input rather than an assumption - the
	// same answer the other path-less call sites give.
	let Return =
		Parser::new(&Allocator, Text, oxc_span::SourceType::ts()).parse();

	let Errors:Vec<String> = R!(Texted_List(Return.diagnostics));

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Collector = Collector { Found:Vec::new(), Property:Name, Text };

	Collector.visit_program(&Return.program);

	let Edit = R!(Take_Some_Or(Collector.Found.first(), Each, {
		return Ok(None);
	}));

	match Edit.Expected.as_str() {
		"true" => {},

		"false" => {
			return Ok(None);
		},

		_ => {
			return Err(vec![format!(
				"{}: the default is `{}`, not a boolean literal",
				Name, Edit.Expected
			)]);
		},
	}

	let Edits = vec![Patch::Edit {
		Start:Edit.Start,

		End:Edit.End,

		Expected:Edit.Expected.clone(),

		Replacement:"false".to_string(),
	}];

	match Patch::Fn(Text, &Edits) {
		Ok(Each) => Ok(Some(format!("{}\n{}", Marker, Each))),

		Err(Cause) => Err(vec![format!("{:?}", Cause)]),
	}
}
