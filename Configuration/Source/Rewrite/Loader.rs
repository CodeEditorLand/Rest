//! # Rewrite::Loader: the workbench loader's base URL, selected by its shape
//!
//! ## What this is
//!
//! Finds the `new URL(\`.../out/\`)` construction that the workbench loader
//! uses to resolve its own modules and replaces it with an origin-relative
//! base. `Absent` when the construction is not there; `AlreadyPresent` when the
//! marker is.
//!
//! ## Why it exists
//!
//! The transform this replaces matched the emitted text of a template literal
//! containing a call, so any change to the argument's formatting skipped the
//! rewrite and the loader kept resolving through a scheme the product does not
//! serve. The construction is a `NewExpression` with one template-literal
//! argument whose last chunk ends in `/out/`; that shape is checkable.
//!
//! ## What it refuses
//!
//! - A construction that is absent: `Absent`, so the caller can refuse the
//!   build rather than ship a loader that resolves nowhere.
//! - A second rewrite: the marker is the evidence.
//! - A parse with errors: the diagnostics are returned.
//!
//! Implementation detail: only the first matching `new URL` is replaced. The
//! loader has one, and replacing several would silently rewrite unrelated
//! resolutions of the same shape.

use oxc_allocator::Allocator;
use oxc_ast::ast::{Argument, Expression, NewExpression};
use oxc_ast_visit::{Visit, walk::walk_new_expression};
use oxc_parser::Parser;
use oxc_span::GetSpan;

use super::{Outcome, Placement, Witness};
use crate::Patch;

/// The marker the rewritten module carries.
pub const Marker:&str = "/* __LAND_WORKBENCH_BASE_URL_REWRITTEN__ */";

/// The replacement expression.
/// The loader base URL, for one placement.
pub fn ReplacementFor(Placement:&Placement) -> String {
	format!("new URL(location.origin + \"{}\")", Placement.Application)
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

		let Argument = match Node.arguments.first() {
			Some(Each) => Each,

			None => {
				return;
			},
		};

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

	let mut Collector = Collector { Text, Found:None };

	Collector.visit_program(&Return.program);

	let (Start, End) = match Collector.Found {
		Some(Each) => Each,

		None => {
			return Ok(Outcome::Absent);
		},
	};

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
		&[Patch::Edit { Start, End, Expected, Replacement:Replacement() }],
	) {
		Ok(Each) => Ok(Outcome::Rewritten(format!("{}\n{}", Marker, Each))),

		Err(Cause) => Err(vec![format!("{:?}", Cause)]),
	}
}
