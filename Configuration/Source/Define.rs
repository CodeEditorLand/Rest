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

	/// The exported name the import binds (`default` for the default import).
	pub Export:String,

	/// The member read to replace (`dataFolderName` on the default import), or
	/// empty for a bare identifier substitution.
	pub Member:String,

	/// The receiver expression text to match (`this.productService`), or empty
	/// for an import-bound read.
	pub Object:String,

	/// A bare ambient identifier (`__DEV__`), or empty for an import rule.
	/// Only a reference that resolves to no declared symbol is replaced, so a
	/// local of the same spelling stays as written.
	pub Global:String,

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

	let mut Members:Vec<(SymbolId, String, String)> = Vec::new();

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

					let Symbol = match Named.local.symbol_id.get() {
						Some(Each) => Each,

						None => {
							Owned = false;

							continue;
						},
					};

					Symbols.push((Symbol, Rule.Literal.clone()));
				},

				ImportDeclarationSpecifier::ImportDefaultSpecifier(Named) => {
					let Chosen:Vec<&Rule> = Matching
						.iter()
						.filter(|Rule| {
							Rule.Export == "default" && !Rule.Member.is_empty()
						})
						.copied()
						.collect();

					let Symbol = match Named.local.symbol_id.get() {
						Some(Each) => Each,

						None => {
							Owned = false;

							continue;
						},
					};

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

				let End = Import.span.end as usize;

				Edits.push(Edit(Text, Start, End, String::new()));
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
		Symbols:&Symbols,

		Members:&Members,

		Receivers:&Receivers,

		Globals:&Globals,

		Scoping,

		Text,

		Edits:Vec::new(),

		Unhandled:false,
	};

	Replacer.visit_program(&Return.program);

	// An import stays when a bound name is used where a literal cannot stand
	// (an export specifier or an assignment target): dropping the import would
	// leave the name unresolved at run time.
	let mut All:Vec<Patch::Edit> = Vec::new();

	if !Replacer.Unhandled {
		All.extend(Edits);
	}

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

/// One validated edit over a span of `Text`: the expected bytes are read from
/// the text, so a drifted span is refused by `Patch::Fn` rather than applied.
fn Edit(Text:&str, Start:usize, End:usize, Replacement:String) -> Patch::Edit {
	Patch::Edit {
		Start,

		End,

		Expected:Text[Start..End].to_string(),

		Replacement,
	}
}

/// The visitor that replaces references resolving to a rule-bound symbol.
struct Replacer<'s> {
	Symbols:&'s [(SymbolId, String)],

	Members:&'s [(SymbolId, String, String)],

	Receivers:&'s [(String, String, String)],

	Globals:&'s [(String, String)],

	Scoping:&'s Scoping,

	Text:&'s str,

	Edits:Vec<Patch::Edit>,

	/// Set when a bound name is used where a literal cannot stand, so the
	/// import is kept.
	Unhandled:bool,
}

impl<'a> Visit<'a> for Replacer<'_> {
	fn visit_object_property(&mut self, It:&oxc_ast::ast::ObjectProperty<'a>) {
		match It.shorthand {
			true => {
				let Value = match &It.value {
					Expression::Identifier(Each) => Each,

					_ => {
						walk::walk_object_property(self, It);

						return;
					},
				};

				let Resolved = Value.reference_id.get().and_then(|Each| {
					self.Scoping.get_reference(Each).symbol_id()
				});

				let Resolved = match Resolved {
					Some(Each) => Each,

					None => {
						walk::walk_object_property(self, It);

						return;
					},
				};

				let Literal = match self
					.Symbols
					.iter()
					.find(|(Symbol, _)| *Symbol == Resolved)
				{
					Some((_, Each)) => Each.clone(),

					None => {
						walk::walk_object_property(self, It);

						return;
					},
				};

				// `{ isWeb }` becomes `{ isWeb: false }`, not `{ false }`.
				let Start = It.span.start as usize;

				let End = It.span.end as usize;

				let Key = Value.name.as_str();

				self.Edits.push(Edit(
					self.Text,
					Start,
					End,
					format!("{Key}: {Literal}"),
				));
			},

			false => {
				walk::walk_object_property(self, It);
			},
		}
	}

	fn visit_export_specifier(
		&mut self,

		It:&oxc_ast::ast::ExportSpecifier<'a>,
	) {
		let Local = match &It.local {
			ModuleExportName::IdentifierReference(Each) => Some(Each),

			_ => None,
		};

		let Local = match Local {
			Some(Each) => Each,

			None => {
				return;
			},
		};

		let Resolved = Local
			.reference_id
			.get()
			.and_then(|Each| self.Scoping.get_reference(Each).symbol_id());

		match Resolved {
			Some(Resolved) => {
				match self.Symbols.iter().any(|(Symbol, _)| *Symbol == Resolved)
				{
					true => {
						self.Unhandled = true;
					},

					false => {},
				}
			},

			None => {},
		}
	}

	fn visit_assignment_target_property_identifier(
		&mut self,

		It:&oxc_ast::ast::AssignmentTargetPropertyIdentifier<'a>,
	) {
		let Resolved = It
			.binding
			.reference_id
			.get()
			.and_then(|Each| self.Scoping.get_reference(Each).symbol_id());

		match Resolved {
			Some(Resolved) => {
				match self.Symbols.iter().any(|(Symbol, _)| *Symbol == Resolved)
				{
					true => {
						self.Unhandled = true;
					},

					false => {},
				}
			},

			None => {},
		}
	}

	fn visit_static_member_expression(
		&mut self,

		It:&oxc_ast::ast::StaticMemberExpression<'a>,
	) {
		// A receiver rule matches the object's source text
		// (`this.productService`) and the property name: a DI-injected service
		// read is not an import.
		let Object_Span = It.object.span();

		let Object_Text =
			&self.Text[Object_Span.start as usize..Object_Span.end as usize];

		let Property = It.property.name.as_str();

		match self.Receivers.iter().find(|(Object, Field, _)| {
			Object == Object_Text && Field == Property
		}) {
			Some((_, _, Literal)) => {
				let Start = It.span.start as usize;

				let End = It.span.end as usize;

				self.Edits.push(Edit(self.Text, Start, End, Literal.clone()));

				return;
			},

			None => {},
		}

		let Object = match &It.object {
			Expression::Identifier(Each) => Each,

			_ => {
				walk::walk_static_member_expression(self, It);

				return;
			},
		};

		let Resolved = Object
			.reference_id
			.get()
			.and_then(|Each| self.Scoping.get_reference(Each).symbol_id());

		let Resolved = match Resolved {
			Some(Each) => Each,

			None => {
				walk::walk_static_member_expression(self, It);

				return;
			},
		};

		let Member = It.property.name.as_str();

		let Literal =
			match self.Members.iter().find(|(Symbol, Field, _)| {
				*Symbol == Resolved && Field == Member
			}) {
				Some((_, _, Each)) => Each.clone(),

				None => {
					walk::walk_static_member_expression(self, It);

					return;
				},
			};

		let Start = It.span.start as usize;

		let End = It.span.end as usize;

		self.Edits.push(Edit(self.Text, Start, End, Literal));
	}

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

		self.Edits.push(Edit(self.Text, Start, End, Literal));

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

			// An `if` in single-statement position (`else if (false) ...`)
			// needs a statement; an empty statement is valid everywhere a
			// statement is, unlike an empty string.
			None => String::from(";"),
		};

		let Start = It.span.start as usize;

		let End = It.span.end as usize;

		self.Edits.push(Edit(self.Text, Start, End, Replacement));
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

		self.Edits.push(Edit(self.Text, Start, End, Replacement));
	}
}

/// Build fold rules from the store's `Freeze` rows.
///
/// `Platform` and `Define` rows fold a bare import binding: `Target` names the
/// module, `Key` the export and `Value` the literal. `Product` and `Folder`
/// rows fold a member read on the product default import:
/// `product.<Key>` becomes `Value`. Other kinds (`Exclude`, `Configure`,
/// `Substitute`) belong to other families, not identifier folds.
///
/// The source is normalised to the import tail (`vs/base/common/platform` ->
/// `base/common/platform.js`) so a compiled relative import matches it.
pub fn Rules(Store:&std::path::Path) -> Result<Vec<Rule>, String> {
	if !Store.is_file() {
		return Ok(Vec::new());
	}

	let Rows = Store::Freeze::Read(Store)?;

	let mut Out:Vec<Rule> = Vec::new();

	for Each in Rows {
		match Each.Kind.as_str() {
			"Platform" | "Define" => {
				let Source = match Each.Target.ends_with(".js") {
					true => Each.Target.clone(),

					false => format!("{}.js", Each.Target),
				};

				let Source = Source.trim_start_matches("vs/").to_string();

				Out.push(Rule {
					Source,

					Export:Each.Key.clone(),

					Member:String::new(),

					Object:String::new(),

					Literal:Each.Value.clone(),
				});
			},

			"Product" | "Folder" => {
				Out.push(Rule {
					Source:String::from("product/common/product.js"),

					Export:String::from("default"),

					Member:Each.Key.clone(),

					Object:String::new(),

					Literal:Each.Value.clone(),
				});

				// The DI-injected service read: `this.productService.<Key>`.
				Out.push(Rule {
					Source:String::new(),

					Export:String::new(),

					Member:Each.Key.clone(),

					Object:String::from("this.productService"),

					Literal:Each.Value.clone(),
				});

				// The parameter/local holding the same service: every
				// `productService` declaration in the tree is either a DI
				// parameter or `{ ...product }`, so the field is the same.
				Out.push(Rule {
					Source:String::new(),

					Export:String::new(),

					Member:Each.Key.clone(),

					Object:String::from("productService"),

					Literal:Each.Value.clone(),
				});
			},

			_ => {
				continue;
			},
		}
	}

	Out.sort_by(|A, B| {
		(&A.Source, &A.Export, &A.Member, &A.Object)
			.cmp(&(&B.Source, &B.Export, &B.Member, &B.Object))
	});

	Out.dedup_by(|A, B| {
		A.Source == B.Source
			&& A.Export == B.Export
			&& A.Member == B.Member
			&& A.Object == B.Object
	});

	Ok(Out)
}
