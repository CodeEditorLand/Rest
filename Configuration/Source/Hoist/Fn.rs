//! # Hoist::Fn: move the top-level function declarations to the front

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

	let Return = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Text,
		SourceType::unambiguous(),
	);

	let Errors:Vec<String> =
		Syntactic::TypeScript::Parse::Diagnostics::Fn(&Return);

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Declarations:Vec<String> = Vec::new();

	let mut Edits:Vec<Patch::Edit::Struct> = Vec::new();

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

		Edits.push(Patch::Edit::Struct {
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

	let Rest = R!(Take_Ok(Patch::Fn::Fn(Text, &Edits), Each, Cause, {
		return Err(vec![format!("{:?}", Cause)]);
	}));

	let mut Result = Hosted::Text::Builder::Struct::New();

	Result.Text(Marker).Text("\n");

	for Each in &Declarations {
		Result.Text(Each).Text("\n");
	}

	Result.Text(&Rest);

	Ok(Outcome::Hoisted(Result.Finish()))
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::Statement;
use Syntactic::TypeScript::Oxc::{GetSpan, SourceType};

use super::{Marker::Const as Marker, Outcome::Enum as Outcome};
use crate::Patch;
