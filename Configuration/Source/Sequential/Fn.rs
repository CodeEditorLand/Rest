//! # Sequential::Fn: replace the side-effect imports with a sequential loader

/// Replace the side-effect imports with a sequential loader.
///
/// # Errors
///
/// Returns the parse diagnostics when `<Text>` fails to parse.
pub fn Fn(Text:&str, Bundled:bool) -> Result<Outcome, Vec<String>> {
	match Bundled {
		true => {
			return Ok(Outcome::Unchanged);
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

	let mut Imports:Vec<String> = Vec::new();

	for Each in &Return.program.body {
		let Declaration = match Each {
			Statement::ImportDeclaration(Each) => Each,

			_ => {
				continue;
			},
		};

		match Declaration
			.specifiers
			.as_ref()
			.map(|Each| Each.is_empty())
			.unwrap_or(true)
		{
			true => {},

			false => {
				continue;
			},
		}

		match Declaration.source.value.as_str() {
			Some(Each) => Imports.push(Each.to_string()),

			None => {},
		}
	}

	match Imports.is_empty() {
		true => {
			return Ok(Outcome::Unchanged);
		},

		false => {},
	}

	Ok(Outcome::Rewritten(Loader(&Imports)))
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::Statement;
use Syntactic::TypeScript::Oxc::SourceType;

use super::{Loader::Fn as Loader, Outcome::Enum as Outcome};
