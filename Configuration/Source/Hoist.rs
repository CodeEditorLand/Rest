//! # Hoist: function declarations first, in their own scope
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Result<Outcome, Vec<String>>`: moves the module's top-level
//!   function declarations to the front, in their original order, and prepends
//!   `Marker`.
//! - `Outcome::Hoisted(<Text>)`: the rewritten module; `AlreadyPresent` when
//!   `Marker` is already in `<Text>`; `Absent` when there is no top-level
//!   function declaration.
//! - `MUST` preserve every declaration's bytes exactly (mechanism: `Patch`
//!   removes the spans and the originals are prepended).
//! - Refuses a parse with diagnostics by returning them as `Err` (mechanism:
//!   `Result`).
//! - Refuses a declaration span outside the source or a patch conflict as `Err`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not hoist a nested declaration: only the module body is reordered.
//! - Does not detect a second hoist beyond the literal `Marker` text.
//!
//! Implementation detail: declarations are removed with `Patch` and prepended
//! in their original order, so the bytes of every declaration are preserved
//! exactly.
//!
//! Because: a bundler may reorder or wrap module bodies, and a declaration a
//! later statement relies on can end up after the call; JavaScript hoists
//! declarations until the body is copied into another scope.

use oxc_allocator::Allocator;
use oxc_ast::ast::Statement;
use oxc_span::{GetSpan, SourceType};

use crate::Patch;

/// The marker the hoisted module carries.
pub const Marker:&str = "/* __LAND_FUNCTIONS_HOISTED__ */";

/// What one hoist did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
	/// The module with its declarations moved to the front.
	Hoisted(String),

	/// The marker was already present.
	AlreadyPresent,

	/// No top-level function declaration.
	Absent,
}

/// Move the top-level function declarations to the front of the module.
///
/// # Errors
///
/// Returns the parser diagnostics when the source does not parse, or an error
/// string when a declaration span is outside the source or a patch conflicts.
pub fn Fn(Text:&str) -> Result<Outcome, Vec<String>> {
	match Text.contains(Marker) {
		true => {
			return Ok(Outcome::AlreadyPresent);
		},

		false => {},
	}

	let Allocator = Allocator::default();

	let Return = Syntactic::TypeScript::Parse::Fn(
		&Allocator,
		Text,
		SourceType::unambiguous(),
	);

	let Errors:Vec<String> = Syntactic::TypeScript::Parse::Diagnostics(&Return);

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Declarations:Vec<String> = Vec::new();

	let mut Edits:Vec<Patch::Edit> = Vec::new();

	for Each in &Return.program.body {
		let Function = match Each {
			Statement::FunctionDeclaration(Each) => Each,

			_ => {
				continue;
			},
		};

		let Span = Function.span();

		let Start = Span.start as usize;

		let End = Span.end as usize;

		let Source = match Text.get(Start..End) {
			Some(Each) => Each.to_string(),

			None => {
				return Err(vec![format!(
					"a declaration span {}..{} is outside the source",
					Start, End
				)]);
			},
		};

		Declarations.push(Source.clone());

		Edits.push(Patch::Edit {
			End,

			Expected:Source,

			Replacement:String::new(),

			Start,
		});
	}

	match Declarations.is_empty() {
		true => {
			return Ok(Outcome::Absent);
		},

		false => {},
	}

	let Rest = R!(Take_Ok(Patch::Fn(Text, &Edits), Each, Cause, {
		return Err(vec![format!("{:?}", Cause)]);
	}));

	let mut Result = String::new();

	Result.push_str(Marker);

	Result.push('\n');

	for Each in &Declarations {
		Result.push_str(Each);

		Result.push('\n');
	}

	Result.push_str(&Rest);

	Ok(Outcome::Hoisted(Result))
}
