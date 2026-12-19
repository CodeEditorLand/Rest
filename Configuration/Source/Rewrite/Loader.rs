//! # Rewrite::Loader: the workbench loader's base URL, selected by its shape
//!
//! ## Contract
//!
//! - `Fn(Text: &str, FilePath: &str) -> Result<Outcome, Vec<String>>`: parses
//!   `<Text>` as `FilePath`'s source type, finds the first `new URL(...)`
//!   whose first argument is a template literal with `/out/` in its last
//!   quasi, and replaces it with `Replacement()`; prepends `Marker`.
//! - `ReplacementFor(Placement: &Placement) -> String`: the loader base URL
//!   expression for one placement (`new URL(location.origin + <application>)`).
//! - `Replacement() -> String`: the base URL for `Witness()`.
//! - `MUST` replace only the first matching construction (mechanism:
//!   `Collector.Found` stops after one match).
//! - Refuses parse errors as `Err(Vec<String>)` diagnostics (mechanism:
//!   `Result`/`match`), and a construction span outside the source as `Err`.
//! - Refuses a missing construction as `Ok(Outcome::Absent)` and a present
//!   marker as `Ok(Outcome::AlreadyPresent)` (mechanism: `match`).
//!
//! ## Limits
//!
//! - The shape test is syntactic: any `new URL(<template with /out/>)` matches,
//!   not only the loader's.
//! - Does not validate the replacement expression; it comes from `Programs`.
//!
//! Implementation detail: only the first matching `new URL` is replaced. The
//! loader has one, and replacing several would silently rewrite unrelated
//! resolutions of the same shape.
//!
//! Because: matching the emitted text of a template literal skipped the rewrite
//! whenever the argument's formatting changed; the `NewExpression` shape is
//! checkable.

use oxc_allocator::Allocator;
use oxc_ast::ast::{Argument, Expression, NewExpression};
use oxc_ast_visit::{Visit, walk::walk_new_expression};
use oxc_parser::Parser;
use oxc_span::GetSpan;

use super::{Outcome, Placement, Witness};
use crate::Patch;

/// The marker the rewritten module carries.
pub const Marker:&str = Store::Vocabulary::Marker::Loader;

/// The loader base URL, for one placement.
pub fn ReplacementFor(Placement:&Placement) -> String {
	crate::Rewrite::Programs::Loader_Base_Url_For(Placement.Application)
}

/// The base URL the current placement produces.
pub fn Replacement() -> String { ReplacementFor(&Witness()) }

/// The module this operation owns.
pub const Module:&str = "vs/code/electron-browser/workbench/workbench.js";

/// Collects the span of the first matching `new URL` argument.
struct Collector<'a> {
	Text:&'a str,

	Found:Option<(usize, usize)>,
}

impl<'a, 'ast> Visit<'ast> for Collector<'a> {
	fn visit_new_expression(&mut self, Node:&NewExpression<'ast>) {
		match self.Found {
			Some(_) => {},

			None => self.Match(Node),
		}

		walk_new_expression(self, Node);
	}
}

impl<'a> Collector<'a> {
	/// Record the span when the node is the loader's base URL.
	fn Match(&mut self, Node:&NewExpression) {
		let Callee = match &Node.callee {
			Expression::Identifier(Each) => Each.name == "URL",

			_ => false,
		};

		match Callee {
			true => {},

			false => {
				return;
			},
		}

		let Argument = R!(Take_Some_Or(Node.arguments.first(), Each, {
			return;
		}));

		let Out = match Argument {
			Argument::TemplateLiteral(Each) => {
				match Each.quasis.last() {
					Some(Each) => Each.value.raw.as_str().contains("/out/"),

					None => false,
				}
			},

			_ => false,
		};

		match Out {
			true => {},

			false => {
				return;
			},
		}

		let Span = Node.span();

		self.Found = Some((Span.start as usize, Span.end as usize));
	}
}

/// Rewrite the loader's base URL, or report that it is not there.
///
/// # Errors
///
/// Returns the parse diagnostics, a message when the construction span is
/// outside the source, or the `Patch` refusal formatted with `Debug`.
pub fn Fn(Text:&str, FilePath:&str) -> Result<Outcome, Vec<String>> {
	match Text.contains(Marker) {
		true => {
			return Ok(Outcome::AlreadyPresent);
		},

		false => {},
	}

	let Allocator = Allocator::default();

	let Return = Parser::new(
		&Allocator,
		Text,
		crate::Classify::SourceType::Fn(FilePath),
	)
	.parse();

	let Errors:Vec<String> = R!(Texted_List(Return.diagnostics));

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Collector = Collector { Found:None, Text };

	Collector.visit_program(&Return.program);

	let (Start, End) =
		R!(Take_Some_Or(Collector.Found, Each, return Ok(Outcome::Absent)));

	let Expected = match Text.get(Start..End) {
		Some(Each) => Each.to_string(),

		None => {
			return Err(vec![format!(
				"{}: the construction span is outside the source",
				FilePath
			)]);
		},
	};

	// Only the construction is replaced; the declaration around it keeps its
	// own text, and the statement's `;` is outside the node's span.
	match Patch::Fn(
		Text,
		&[Patch::Edit { End, Expected, Replacement:Replacement(), Start }],
	) {
		Ok(Each) => Ok(Outcome::Rewritten(format!("{}\n{}", Marker, Each))),

		Err(Cause) => Err(vec![format!("{:?}", Cause)]),
	}
}
