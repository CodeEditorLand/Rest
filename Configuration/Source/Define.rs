//! # Define: an imported export becomes a literal at every read
//!
//! ## What this is
//!
//! `Fn` takes a caller-supplied table of fold rules (`Source`, `Export`,
//! `Literal`), substitutes every identifier reference that resolves to a
//! matching import binding with the literal, removes an import whose every
//! specifier was substituted, and folds `if (true/false)` and
//! `cond ? a : b` over the boolean literals the substitution produced.
//!
//! ## Why it exists
//!
//! VS Code decides platform, product and folder facts at module load from
//! `platform.ts`, `product.json` and environment variables. A build variant
//! already knows those facts, so the reads can be replaced with constants and
//! the dead branches dropped - the same `(module, export) -> literal` shape a
//! bundler calls `define`. The table is the caller's product policy (a
//! `Freeze` row set); the compiler holds no values of its own.
//!
//! ## What it refuses
//!
//! - A rule with an empty source, export or literal: ignored rather than
//!   substituted with nothing.
//! - A name-matched rewrite: a reference is replaced only when `oxc_semantic`
//!   resolves it to the imported binding, so a shadowed local of the same
//!   spelling stays as written.
//! - A partial import: an import is removed only when every specifier matched a
//!   rule; a default or namespace specifier keeps it.
//! - A parse or patch failure: returned as diagnostics, never a half edit.

use oxc_allocator::Allocator;
use oxc_ast::ast::{
	ConditionalExpression,
	Expression,
	IfStatement,
	ImportDeclarationSpecifier,
	ModuleExportName,
	Statement,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_semantic::{Scoping, SemanticBuilder};
use oxc_span::GetSpan;
use oxc_syntax::symbol::SymbolId;

use crate::Patch;

/// One fold rule: an export of one module becomes a literal at every read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
	/// The module specifier the import names (`./platform.js` or its tail).
	pub Source:String,

	/// The exported name the import binds.
	pub Export:String,

	/// The literal that replaces every read (`true`, `"macOS"`).
	pub Literal:String,
}

/// Substitute the matching imports, then fold the boolean branches.
///
/// Returns `None` when no rule owns the module.
pub fn Fn(
	Text:&str,

	Path:&str,

	Rules:&[Rule],
) -> Result<Option<String>, Vec<String>> {
	if Rules.is_empty() {
		return Ok(None);
	}

	let Current = match Substitute(Text, Path, Rules)? {
		Some(Each) => Each,

		None => {
			return Ok(None);
		},
	};

	let Folded = Fold(&Current, Path)?;

	Ok(Some(Folded.unwrap_or(Current)))
}

/// Whether a module specifier names a rule's source.
fn Matches(Source:&str, Rule:&str) -> bool {
	if Rule.is_empty() {
		return false;
	}

	let Tail = Rule.trim_start_matches("./");

	Source == Rule || Source == Tail || Source.ends_with(&format!("/{Tail}"))
}

/// The imported name of a module-export name.
fn Imported(It:&ModuleExportName) -> String {
	match It {
		ModuleExportName::IdentifierName(Each) => {
			Each.name.as_str().to_string()
		},

		ModuleExportName::IdentifierReference(Each) => {
			Each.name.as_str().to_string()
		},

		ModuleExportName::StringLiteral(Each) => {
			Each.value.as_str().unwrap_or("").to_string()
		},
	}
}

/// Replace every reference to a rule-bound import with its literal.
fn Substitute(
	Text:&str,

	Path:&str,

	Rules:&[Rule],
) -> Result<Option<String>, Vec<String>> {
	let Allocator = Allocator::default();

	let Return =
		Parser::new(&Allocator, Text, crate::Classify::SourceType::Fn(Path))
			.parse();

	let Errors:Vec<String> = R!(Texted_List(Return.diagnostics));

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
			let Errors:Vec<String> = R!(Texted_List(Built.diagnostics));

			return Err(Errors);
		},
	}

	let Scoping:&Scoping = Built.semantic.scoping();

	let mut Symbols:Vec<(SymbolId, String)> = Vec::new();

	let mut Edits:Vec<Patch::Edit> = Vec::new();

	for Each in &Return.program.body {
		let Import = match Each {
			Statement::ImportDeclaration(Each) => Each,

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

		let Specifiers = match &Import.specifiers {
			Some(Each) => Each,

			None => {
				continue;
			},
		};

		let mut Owned = !Specifiers.is_empty();

		for Specifier in Specifiers {
			let Named = match Specifier {
				ImportDeclarationSpecifier::ImportSpecifier(Each) => Each,

				_ => {
					Owned = false;

					continue;
				},
			};

			let Imported = Imported(&Named.imported);

			let Rule =
				match Matching.iter().find(|Rule| Rule.Export == Imported) {
					Some(Each) => *Each,

					None => {
						Owned = false;

						continue;
					},
				};

			let Symbol = match Named.local.symbol_id.get() {
				Some(Each) => Each,

				None => {
					Owned = false;

					continue;
				},
			};

			Symbols.push((Symbol, Rule.Literal.clone()));
		}

		// Every specifier was substituted: the import has no reader left.
		match Owned {
			true => {
				let Start = Import.span.start as usize;

				let End = Import.span.end as usize;

				Edits.push(Patch::Edit {
					Start,

					End,

					Expected:Text[Start..End].to_string(),

					Replacement:String::new(),
				});
			},

			false => {},
		}
	}

	match Symbols.is_empty() {
		true => {
			return Ok(None);
		},

		false => {},
	}

	let mut Replacer =
		Replacer { Symbols:&Symbols, Scoping, Text, Edits:Vec::new() };

	Replacer.visit_program(&Return.program);

	let mut All = Edits;

	All.extend(Replacer.Edits);

	match All.is_empty() {
		true => Ok(None),

		false => {
			match Patch::Fn(Text, &All) {
				Ok(Each) => Ok(Some(Each)),

				Err(Each) => {
					Err(vec![format!("define patch refused: {Each:?}")])
				},
			}
		},
	}
}

/// The visitor that replaces references resolving to a rule-bound symbol.
struct Replacer<'s> {
	Symbols:&'s [(SymbolId, String)],

	Scoping:&'s Scoping,

	Text:&'s str,

	Edits:Vec<Patch::Edit>,
}

impl<'a> Visit<'a> for Replacer<'_> {
	fn visit_identifier_reference(
		&mut self,
		It:&oxc_ast::ast::IdentifierReference<'a>,
	) {
		let Resolved = It
			.reference_id
			.get()
			.and_then(|Each| self.Scoping.get_reference(Each).symbol_id());

		let Resolved = match Resolved {
			Some(Each) => Each,

			None => {
				walk::walk_identifier_reference(self, It);

				return;
			},
		};

		let Literal =
			match self.Symbols.iter().find(|(Symbol, _)| *Symbol == Resolved) {
				Some((_, Each)) => Each.clone(),

				None => {
					walk::walk_identifier_reference(self, It);

					return;
				},
			};

		let Start = It.span.start as usize;

		let End = It.span.end as usize;

		self.Edits.push(Patch::Edit {
			Start,

			End,

			Expected:self.Text[Start..End].to_string(),

			Replacement:Literal,
		});

		walk::walk_identifier_reference(self, It);
	}
}

/// Fold `if (true/false)` and boolean ternaries over one text.
fn Fold(Text:&str, Path:&str) -> Result<Option<String>, Vec<String>> {
	let Allocator = Allocator::default();

	let Return =
		Parser::new(&Allocator, Text, crate::Classify::SourceType::Fn(Path))
			.parse();

	let Errors:Vec<String> = R!(Texted_List(Return.diagnostics));

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Folder = Folder { Text, Edits:Vec::new() };

	Folder.visit_program(&Return.program);

	match Folder.Edits.is_empty() {
		true => Ok(None),

		false => {
			match Patch::Fn(Text, &Folder.Edits) {
				Ok(Each) => Ok(Some(Each)),

				Err(Each) => {
					Err(vec![format!("define fold refused: {Each:?}")])
				},
			}
		},
	}
}

/// The visitor that replaces a boolean-tested `if` or ternary by its branch.
struct Folder<'s> {
	Text:&'s str,

	Edits:Vec<Patch::Edit>,
}

impl<'a> Visit<'a> for Folder<'_> {
	fn visit_if_statement(&mut self, It:&IfStatement<'a>) {
		let Test = match &It.test {
			Expression::BooleanLiteral(Each) => Some(Each.value),

			_ => None,
		};

		let Value = match Test {
			Some(Each) => Each,

			None => {
				walk::walk_if_statement(self, It);

				return;
			},
		};

		let Chosen = match Value {
			true => Some(&It.consequent),

			false => It.alternate.as_ref(),
		};

		let Replacement = match Chosen {
			Some(Stmt) => {
				let Span = Stmt.span();

				self.Text[Span.start as usize..Span.end as usize].to_string()
			},

			None => String::new(),
		};

		let Start = It.span.start as usize;

		let End = It.span.end as usize;

		self.Edits.push(Patch::Edit {
			Start,

			End,

			Expected:self.Text[Start..End].to_string(),

			Replacement,
		});
	}

	fn visit_conditional_expression(&mut self, It:&ConditionalExpression<'a>) {
		let Test = match &It.test {
			Expression::BooleanLiteral(Each) => Some(Each.value),

			_ => None,
		};

		let Value = match Test {
			Some(Each) => Each,

			None => {
				walk::walk_conditional_expression(self, It);

				return;
			},
		};

		let Chosen = match Value {
			true => &It.consequent,

			false => &It.alternate,
		};

		let Span = Chosen.span();

		let Replacement =
			self.Text[Span.start as usize..Span.end as usize].to_string();

		let Start = It.span.start as usize;

		let End = It.span.end as usize;

		self.Edits.push(Patch::Edit {
			Start,

			End,

			Expected:self.Text[Start..End].to_string(),

			Replacement,
		});
	}
}
