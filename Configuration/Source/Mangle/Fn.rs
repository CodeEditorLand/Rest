//! # Mangle::Fn: rename every distinct `#private` name in one emitted module

/// Rename every distinct `#private` name in one emitted module.
///
/// Returns `None` when the module has no `#private` name.
///
/// # Errors
///
/// Returns the parser diagnostics when the text does not parse, and the patch
/// refusal when a rename span does not land on the bytes it was read from.
pub fn Fn(Text:&str) -> Result<Option<String>, Vec<String>> {
	// Fast path: a module without `#` cannot declare a private member.
	if !Text.contains('#') {
		return Ok(None);
	}

	let Allocator = Allocator::default();

	let Return = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Text,
		SourceType::mjs(),
	);

	let Errors:Vec<String> =
		Syntactic::TypeScript::Parse::Diagnostics::Fn(&Return);

	if !Errors.is_empty() {
		return Err(Errors);
	}

	let mut Collect =
		Collector { Names:Vec::new(), _Mark:std::marker::PhantomData };

	Syntactic::TypeScript::Traverse::Fn(&Return.program, &mut Collect);

	if Collect.Names.is_empty() {
		return Ok(None);
	}

	let mut Map:HashMap<String, String> = HashMap::new();

	for (Index, Name) in Collect.Names.iter().enumerate() {
		Map.insert(Name.clone(), Short(Index));
	}

	let mut Edits:Vec<Patch::Edit::Struct> = Vec::new();

	struct Renamer<'a, 'm> {
		Text:&'a str,

		Map:&'m HashMap<String, String>,

		Edits:Vec<Patch::Edit::Struct>,
	}

	impl<'a> Visit<'a> for Renamer<'a, '_> {
		fn visit_private_identifier(&mut self, It:&PrivateIdentifier<'a>) {
			let Original = It.name.as_str();

			if let Some(Short_Name) = self.Map.get(Original) {
				let Start = It.span.start as usize;

				let End = It.span.end as usize;

				if let Some(Expected) = self.Text.get(Start..End) {
					self.Edits.push(Patch::Edit::Struct {
						Start,

						End,

						Expected:Expected.to_string(),

						Replacement:format!("#{Short_Name}"),
					});
				}
			}

			walk::walk_private_identifier(self, It);
		}
	}

	let mut Rename = Renamer { Text, Map:&Map, Edits:Vec::new() };

	Syntactic::TypeScript::Traverse::Fn(&Return.program, &mut Rename);

	// `Renamer` borrows the program from `Allocator`; collect the edits and
	// drop the AST before the patch runs.
	let Edits = Rename.Edits;

	match crate::Patch::Fn::Fn(Text, &Edits) {
		Ok(Next) => Ok(Some(Next)),

		Err(Why) => Err(vec![format!("mangle patch refused: {Why:?}")]),
	}
}

use std::collections::HashMap;

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::PrivateIdentifier;
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::SourceType;

use super::{Collector::Struct as Collector, Short::Fn as Short};
use crate::Patch;
