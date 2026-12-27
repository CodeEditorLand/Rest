//! # StaticBlock::Fn: rewrite the class's self-references inside its static blocks

/// Rewrite the class's self-references inside its static blocks.
///
/// # Errors
///
/// Returns the parser diagnostics when `<Text>` does not parse, and one
/// message when a found span lies outside the source or `Patch::Fn::Fn` refuses
/// the edit.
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

	let Semantic =
		Syntactic::TypeScript::Oxc::Semantic::SemanticBuilder::new().build(&Return.program).semantic;

	let Scoping = Semantic.scoping();

	let mut Found:Vec<(usize, usize)> = Vec::new();

	for Each in &Return.program.body {
		let Class = match Each {
			Statement::ClassDeclaration(Each) => Some(Each.as_ref()),

			Statement::ExportDeclaration(Each) => {
				match &Each.declaration {
					Declaration::ClassDeclaration(Each) => Some(Each.as_ref()),

					_ => None,
				}
			},

			_ => None,
		};

		let Some(Class) = Class else {
			continue;
		};

		let Name = match &Class.id {
			Some(Each) => Each.name.as_str(),

			None => {
				continue;
			},
		};

		let Symbol = Class.id.as_ref().and_then(|Each| Each.symbol_id.get());

		for Element in &Class.body.body {
			let Block = match Element {
				ClassElement::StaticBlock(Each) => Each,

				_ => {
					continue;
				},
			};

			for Statement in &Block.body {
				let mut Refs = Refs { Found:Vec::new(), Name, Scoping, Symbol };

				Refs.visit_statement(Statement);

				Found.extend(Refs.Found);
			}
		}
	}

	match Found.is_empty() {
		true => {
			return Ok(Outcome::Absent);
		},

		false => {},
	}

	let mut Edits:Vec<Patch::Edit::Struct> = Vec::new();

	for (Start, End) in Found {
		let Expected = match Text.get(Start..End) {
			Some(Each) => Each.to_string(),

			None => {
				return Err(vec![format!(
					"a reference span {}..{} is outside the source",
					Start, End
				)]);
			},
		};

		Edits.push(Patch::Edit::Struct {
			End,

			Expected,

			Replacement:"this".to_string(),

			Start,
		});
	}

	match Patch::Fn::Fn(Text, &Edits) {
		Ok(Each) => Ok(Outcome::Rewritten(format!("{}\n{}", Marker, Each))),

		Err(Cause) => Err(vec![format!("{:?}", Cause)]),
	}
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{ClassElement, Declaration, Statement};
use Syntactic::TypeScript::Traverse::Visit;
use Syntactic::TypeScript::Oxc::SourceType;

use crate::Patch;
use super::{
	Marker::Const as Marker,
	Outcome::Enum as Outcome,
	Refs::Struct as Refs,
};
