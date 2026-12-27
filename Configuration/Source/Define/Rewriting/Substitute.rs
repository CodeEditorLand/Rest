//! # Define::Rewriting::Substitute: replace every rule-bound import with its literal

/// Replace every reference to a rule-bound import with its literal.
pub(in crate::Define) fn Fn(
	Text:&str,

	Path:&str,

	Rules:&[Rule],
) -> Result<Option<String>, Vec<String>> {
	// A module that mentions none of the rule sources cannot import one of
	// them; skip the parse for the common case. Receiver and global rules do
	// not name a module, so their presence keeps the parse.

	if !Rules
		.iter()
		.any(|Rule| !Rule.Object.is_empty() || !Rule.Global.is_empty())
		&& !Rules.iter().any(|Rule| {
			let Tail = Rule.Source.trim_start_matches("./");

			!Tail.is_empty() && Text.contains(Tail)
		}) {
		return Ok(None);
	}

	let Allocator = Allocator::default();

	let Return = Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, Path);

	let Errors:Vec<String> =
		Syntactic::TypeScript::Parse::Diagnostics::Fn(&Return);

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let Built = SemanticBuilder::new().build(&Return.program);

	match Built.diagnostics.has_errors() {
		false => {},

		true => {
			return Err({
				let Eliminated:Vec<String> = R!(Texted_List(Built.diagnostics));

				Eliminated
			});
		},
	}

	let Scoping:&Scoping = Built.semantic.scoping();

	let mut Symbols:Vec<(SymbolId, String)> = Vec::new();

	let mut Members:Vec<(SymbolId, String, String)> = Vec::new();

	let mut Edits:Vec<Patch::Edit::Struct> = Vec::new();

	for Each in &Return.program.body {
		let Import = match Each {
			Syntactic::TypeScript::Oxc::Ast::ast::Statement::ImportDeclaration(Each) => Each,

			_ => {
				continue;
			},
		};

		let Source = Import.source.value.as_str().unwrap_or("");

		let Matching:Vec<&Rule> =
			Rules.iter().filter(|Rule| Matches(Source, &Rule.Source)).collect();

		match Matching.is_empty() {
			true => {
				continue;
			},

			false => {},
		}

		let Specifiers = R!(Take_Some_Or(&Import.specifiers, Each, {
			continue;
		}));

		let mut Owned = !Specifiers.is_empty();

		for Specifier in Specifiers {
			match Specifier {
				ImportDeclarationSpecifier::ImportSpecifier(Named) => {
					let Imported = Imported(&Named.imported);

					let Rule = match Matching.iter().find(|Rule| {
						Rule.Member.is_empty() && Rule.Export == Imported
					}) {
						Some(Each) => *Each,

						None => {
							Owned = false;

							continue;
						},
					};

					Symbols.push((
						R!(Take_Some_Or(Named.local.symbol_id.get(), Each, {
							Owned = false;

							continue;
						})),
						Rule.Literal.clone(),
					));
				},

				ImportDeclarationSpecifier::ImportDefaultSpecifier(Named) => {
					let Chosen:Vec<&Rule> = Matching
						.iter()
						.filter(|Rule| {
							Rule.Export == "default" && !Rule.Member.is_empty()
						})
						.copied()
						.collect();

					let Symbol =
						R!(Take_Some_Or(Named.local.symbol_id.get(), Each, {
							Owned = false;

							continue;
						}));

					match Chosen.is_empty() {
						true => {
							Owned = false;
						},

						false => {
							for Rule in Chosen {
								Members.push((
									Symbol,
									Rule.Member.clone(),
									Rule.Literal.clone(),
								));
							}
						},
					}
				},

				_ => {
					Owned = false;
				},
			}
		}

		// Every specifier was substituted: the import has no reader left.
		match Owned {
			true => {
				let Start = Import.span.start as usize;

				Edits.push(Edit(
					Text,
					Start,
					Import.span.end as usize,
					String::new(),
				));
			},

			false => {},
		}
	}

	let Receivers:Vec<(String, String, String)> = Rules
		.iter()
		.filter(|Each| !Each.Object.is_empty())
		.map(|Each| {
			(Each.Object.clone(), Each.Member.clone(), Each.Literal.clone())
		})
		.collect();

	let Globals:Vec<(String, String)> = Rules
		.iter()
		.filter(|Each| !Each.Global.is_empty())
		.map(|Each| (Each.Global.clone(), Each.Literal.clone()))
		.collect();

	match Symbols.is_empty()
		&& Members.is_empty()
		&& Receivers.is_empty()
		&& Globals.is_empty()
	{
		true => {
			return Ok(None);
		},

		false => {},
	}

	let mut Replacer = Replacer {
		Edits:Vec::new(),

		Globals:&Globals,

		Members:&Members,

		Receivers:&Receivers,

		Scoping,

		Symbols:&Symbols,

		Text,

		Unhandled:false,
	};

	Syntactic::TypeScript::Traverse::Fn(&Return.program, &mut Replacer);

	// An import stays when a bound name is used where a literal cannot stand
	// (an export specifier or an assignment target): dropping the import would
	// leave the name unresolved at run time.
	let mut All:Vec<Patch::Edit::Struct> = Vec::new();

	if !Replacer.Unhandled {
		All.extend(Edits);
	}

	All.extend(Replacer.Edits);

	match All.is_empty() {
		true => Ok(None),

		false => {
			match Patch::Fn::Fn(Text, &All) {
				Ok(Each) => Ok(Some(Each)),

				Err(Each) => {
					Err(vec![format!("define patch refused: {Each:?}")])
				},
			}
		},
	}
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::ImportDeclarationSpecifier;
use Syntactic::TypeScript::Traverse::Visit;
use Syntactic::TypeScript::Oxc::Semantic::{Scoping, SemanticBuilder};
use Syntactic::TypeScript::Oxc::GetSpan;
use Syntactic::TypeScript::Oxc::Syntax::symbol::SymbolId;

use crate::Patch;
use super::{
	super::Rule::Struct as Rule,
	Edit::Fn as Edit,
	Imported::Fn as Imported,
	Matches::Fn as Matches,
	Replacer::Struct as Replacer,
};
