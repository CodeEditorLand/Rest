//! # Hoist: function declarations first, in their own scope
//!
//! ## What this is
//!
//! Moves the top-level function declarations of a module to the front of it,
//! keeping their relative order, and marks the result.
//!
//! ## Why it exists
//!
//! A bundler may reorder or wrap module bodies, and a function declaration that
//! a later statement relies on can end up after the call. JavaScript hoists
//! declarations, so this is normally invisible; it stops being invisible when
//! the body is copied into another scope. The transform this replaces did the
//! same job with a hand-written lexical scan that had to detect where an import
//! statement ended.
//!
//! ## What it refuses
//!
//! - A module with no top-level function declaration: `Absent`.
//! - A nested declaration: not moved, because moving it would change which
//!   scope it is visible in. Only the module's own body is reordered.
//! - A second hoist: the marker is the evidence.
//! - A parse with errors: the diagnostics are returned.
//!
//! Implementation detail: declarations are removed with `Patch` and prepended
//! in their original order, so the bytes of every declaration are preserved
//! exactly.

use oxc_allocator::Allocator;
use oxc_ast::ast::Statement;
use oxc_parser::Parser;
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
pub fn Fn(Text:&str) -> Result<Outcome, Vec<String>> {
	match Text.contains(Marker) {
		true => {
			return Ok(Outcome::AlreadyPresent);
		},

		false => {},
	}

	let Allocator = Allocator::default();

	let Return =
		Parser::new(&Allocator, Text, SourceType::unambiguous()).parse();

	let Errors:Vec<String> =
		Return.diagnostics.iter().map(|Each| Each.to_string()).collect();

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
			Start,

			End,

			Expected:Source,

			Replacement:String::new(),
		});
	}

	match Declarations.is_empty() {
		true => {
			return Ok(Outcome::Absent);
		},

		false => {},
	}

	let Rest = match Patch::Fn(Text, &Edits) {
		Ok(Each) => Each,

		Err(Cause) => {
			return Err(vec![format!("{:?}", Cause)]);
		},
	};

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
