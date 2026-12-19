//! # Define: an imported export becomes a literal at every read
//!
//! ## Contract
//!
//! - `Rule`: one fold rule (`Source`, `Export`, `Member`, `Object`, `Global`,
//!   `Literal`); an empty selector field means the rule does not apply to that
//!   form.
//! - `Fn(<Text>, <Path>, &[Rule]) -> Result<Option<String>, Vec<String>>`:
//!   substitutes matching import, member and global reads with their literals,
//!   then folds constant-tested branches and expressions; `Ok(None)` when the
//!   rule list is empty or no rule owns the module.
//! - `Rules(&Path, Option<&str>) -> Result<Vec<Rule>, String>`: builds fold
//!   rules from the store's `Freeze` rows (`Platform`, `Define`, `Product`,
//!   `Folder`), scoped to one variant when given, normalised to the import tail
//!   and sorted/deduplicated.
//! - `Variant() -> Option<String>`: reads `ProductFlavor` from the environment,
//!   treating an empty value as absent.
//! - `MUST` substitute a reference only when `oxc_semantic` resolves it to the
//!   rule-bound symbol, or it is an unresolved global a rule names; a shadowed
//!   local of the same spelling stays as written.
//! - `MUST` remove an import only when every specifier matched a rule and no
//!   bound name is used where a literal cannot stand (export specifier or
//!   assignment target) (mechanism: `Replacer.Unhandled`).
//! - Refuses parse, semantic or patch failures as `Err` diagnostics, never a
//!   half edit (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `Literal` is inserted verbatim and is not validated; an empty literal
//!   substitutes the empty string.
//! - Folding runs at most four passes, so a chain needing more stays partly
//!   folded.
//! - Receiver rules match exact source text and property name; global rules
//!   apply only to unresolved references.
//! - `Rules` returns no rules when the store file is absent and ignores row
//!   kinds other than `Platform`, `Define`, `Product` and `Folder`.
//!
//! Because: a build variant already knows platform, product and folder facts,
//! so the `(module, export) -> literal` table is the caller's product policy
//! and the compiler holds no values of its own.

use oxc_allocator::Allocator;
use oxc_ast::ast::{
	BinaryExpression,
	ConditionalExpression,
	Expression,
	IfStatement,
	ImportDeclarationSpecifier,
	LogicalExpression,
	ModuleExportName,
	Statement,
	UnaryExpression,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_semantic::{Scoping, SemanticBuilder};
use oxc_span::GetSpan;
use oxc_syntax::{
	operator::{BinaryOperator, LogicalOperator, UnaryOperator},
	symbol::SymbolId,
};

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
///
/// # Errors
///
/// Returns the parse, semantic or patch diagnostics when substitution or
/// folding fails.
pub fn Fn(
	Text:&str,

	Path:&str,

	Rules:&[Rule],
) -> Result<Option<String>, Vec<String>> {
	if Rules.is_empty() {
		return Ok(None);
	}

	let Current = R!(Take_Some_Or(Substitute(Text, Path, Rules)?, Each, {
		return Ok(None);
	}));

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
	// A module that mentions none of the rule sources cannot import one of
	// them; skip the parse for the common case. Receiver and global rules do
	// not name a module, so their presence keeps the parse.
	let Direct = Rules
		.iter()
		.any(|Rule| !Rule.Object.is_empty() || !Rule.Global.is_empty());

	let Mentioned = Rules.iter().any(|Rule| {
		let Tail = Rule.Source.trim_start_matches("./");

		!Tail.is_empty() && Text.contains(Tail)
	});

	if !Direct && !Mentioned {
		return Ok(None);
	}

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

					let Symbol =
						R!(Take_Some_Or(Named.local.symbol_id.get(), Each, {
							Owned = false;

							continue;
						}));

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
		Edits:Vec::new(),

		Globals:&Globals,

		Members:&Members,

		Receivers:&Receivers,

		Scoping,

		Symbols:&Symbols,

		Text,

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
		End,

		Expected:Text[Start..End].to_string(),

		Replacement,

		Start,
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

				let Resolved = R!(Take_Some_Or(Resolved, Each, {
					// `{ __DEV__ }` becomes `{ __DEV__: true }` when the
					// reference is an unresolved global a rule names.
					if Value.reference_id.get().is_some() {
						if let Some((_, Literal)) =
							self.Globals.iter().find(|(Name, _)| {
								Name.as_str() == Value.name.as_str()
							}) {
							let Start = It.span.start as usize;

							let End = It.span.end as usize;

							let Key = Value.name.as_str();

							self.Edits.push(Edit(
								self.Text,
								Start,
								End,
								format!("{Key}: {Literal}"),
							));

							return;
						}
					}

					walk::walk_object_property(self, It);

					return;
				}));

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

		let Local = R!(Take_Some_Or(Local, Each, {
			return;
		}));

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

		let Resolved = R!(Take_Some_Or(Resolved, Each, {
			walk::walk_static_member_expression(self, It);

			return;
		}));

		let Member = It.property.name.as_str();

		let Literal = match self
			.Members
			.iter()
			.find(|(Symbol, Field, _)| *Symbol == Resolved && Field == Member)
		{
			Some((_, _, Each)) => Each.clone(),

			None => {
				// A member read the rules do not cover still needs the
				// import: keep it rather than emit a dangling identifier.
				if self.Members.iter().any(|(Symbol, ..)| *Symbol == Resolved) {
					self.Unhandled = true;
				}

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

		let Resolved = R!(Take_Some_Or(Resolved, Each, {
			// An unresolved reference is a global: a rule may name it.
			if It.reference_id.get().is_some() {
				if let Some((_, Literal)) = self
					.Globals
					.iter()
					.find(|(Name, _)| Name.as_str() == It.name.as_str())
				{
					let Start = It.span.start as usize;

					let End = It.span.end as usize;

					self.Edits.push(Edit(
						self.Text,
						Start,
						End,
						Literal.clone(),
					));

					return;
				}
			}

			walk::walk_identifier_reference(self, It);

			return;
		}));

		let Literal = match self
			.Symbols
			.iter()
			.find(|(Symbol, _)| *Symbol == Resolved)
		{
			Some((_, Each)) => Each.clone(),

			None => {
				// A bare read of an import that also has member rules
				// keeps the import alive.
				if self.Members.iter().any(|(Symbol, ..)| *Symbol == Resolved) {
					self.Unhandled = true;
				}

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

/// Fold constant-tested branches and constant expressions to a fixed point.
fn Fold(Text:&str, Path:&str) -> Result<Option<String>, Vec<String>> {
	let mut Current = Text.to_string();

	let mut Changed = false;

	for _ in 0..4 {
		match Fold_Once(&Current, Path)? {
			Some(Each) => {
				Current = Each;

				Changed = true;
			},

			None => {
				break;
			},
		}
	}

	match Changed {
		true => Ok(Some(Current)),

		false => Ok(None),
	}
}

/// One fold pass over one text.
fn Fold_Once(Text:&str, Path:&str) -> Result<Option<String>, Vec<String>> {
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

	let mut Folder = Folder { Edits:Vec::new(), Text };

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

/// A constant value the folder can reason about.
#[derive(Clone, Debug, PartialEq)]
enum Const {
	Bool(bool),

	Number(f64),

	Text(String),

	Null,

	Undefined,
}

impl Const {
	/// JavaScript truthiness of the value.
	fn Truthy(&self) -> bool {
		match self {
			Self::Bool(Each) => *Each,

			Self::Number(Each) => *Each != 0.0 && !Each.is_nan(),

			Self::Text(Each) => !Each.is_empty(),

			Self::Null | Self::Undefined => false,
		}
	}

	/// The JavaScript literal text for the value.
	fn Text(&self) -> String {
		match self {
			Self::Bool(Each) => Each.to_string(),

			Self::Number(Each) => {
				match Each.fract() == 0.0 && Each.abs() < 1e15 {
					true => format!("{}", *Each as i64),

					false => Each.to_string(),
				}
			},

			Self::Text(Each) => format!("{Each:?}"),

			Self::Null => String::from("null"),

			Self::Undefined => String::from("undefined"),
		}
	}

	/// Equality of two constants of the same kind.
	fn Equal(&self, Other:&Self) -> bool {
		match (self, Other) {
			(Self::Bool(A), Self::Bool(B)) => A == B,

			(Self::Number(A), Self::Number(B)) => A == B,

			(Self::Text(A), Self::Text(B)) => A == B,

			(Self::Null, Self::Null) => true,

			(Self::Undefined, Self::Undefined) => true,

			_ => false,
		}
	}
}

/// Evaluate an expression to a constant, when every operand is one.
fn Constant(Expr:&Expression<'_>) -> Option<Const> {
	match Expr {
		Expression::BooleanLiteral(Each) => Some(Const::Bool(Each.value)),

		Expression::NumericLiteral(Each) => Some(Const::Number(Each.value)),

		Expression::StringLiteral(Each) => {
			Some(Const::Text(Each.value.as_str()?.to_string()))
		},

		Expression::NullLiteral(_) => Some(Const::Null),

		Expression::Identifier(Each) => {
			match Each.name.as_str() == "undefined"
				&& Each.reference_id.get().is_some()
			{
				true => Some(Const::Undefined),

				false => None,
			}
		},

		Expression::UnaryExpression(Each) => {
			let Value = Constant(&Each.argument)?;

			match Each.operator {
				UnaryOperator::LogicalNot => Some(Const::Bool(!Value.Truthy())),

				UnaryOperator::UnaryNegation => {
					match Value {
						Const::Number(Each) => Some(Const::Number(-Each)),

						_ => None,
					}
				},

				UnaryOperator::UnaryPlus => {
					match Value {
						Const::Number(_) => Some(Value),

						_ => None,
					}
				},

				UnaryOperator::Void => Some(Const::Undefined),

				_ => None,
			}
		},

		Expression::LogicalExpression(Each) => {
			let Left = Constant(&Each.left)?;

			match Each.operator {
				LogicalOperator::Or => {
					match Left.Truthy() {
						true => Some(Left),

						false => Constant(&Each.right),
					}
				},

				LogicalOperator::And => {
					match Left.Truthy() {
						true => Constant(&Each.right),

						false => Some(Left),
					}
				},

				LogicalOperator::Coalesce => {
					match matches!(Left, Const::Null | Const::Undefined) {
						true => Constant(&Each.right),

						false => Some(Left),
					}
				},
			}
		},

		Expression::BinaryExpression(Each) => {
			let Left = Constant(&Each.left)?;

			let Right = Constant(&Each.right)?;

			match Each.operator {
				BinaryOperator::StrictEquality | BinaryOperator::Equality => {
					Some(Const::Bool(Left.Equal(&Right)))
				},

				BinaryOperator::StrictInequality
				| BinaryOperator::Inequality => Some(Const::Bool(!Left.Equal(&Right))),

				BinaryOperator::Addition => {
					match (&Left, &Right) {
						(Const::Text(A), Const::Text(B)) => {
							Some(Const::Text(format!("{A}{B}")))
						},

						(Const::Number(A), Const::Number(B)) => {
							Some(Const::Number(A + B))
						},

						_ => None,
					}
				},

				BinaryOperator::Subtraction => {
					match (Left, Right) {
						(Const::Number(A), Const::Number(B)) => {
							Some(Const::Number(A - B))
						},

						_ => None,
					}
				},

				BinaryOperator::LessThan => {
					match (Left, Right) {
						(Const::Number(A), Const::Number(B)) => {
							Some(Const::Bool(A < B))
						},

						_ => None,
					}
				},

				_ => None,
			}
		},

		_ => None,
	}
}

/// The visitor that replaces a constant-tested branch or constant expression
/// by its value.
struct Folder<'s> {
	Text:&'s str,

	Edits:Vec<Patch::Edit>,
}

impl<'a> Visit<'a> for Folder<'_> {
	fn visit_if_statement(&mut self, It:&IfStatement<'a>) {
		if let Some(Value) = Constant(&It.test) {
			let Chosen = match Value.Truthy() {
				true => Some(&It.consequent),

				false => It.alternate.as_ref(),
			};

			let Replacement = match Chosen {
				Some(Stmt) => {
					let Span = Stmt.span();

					self.Text[Span.start as usize..Span.end as usize]
						.to_string()
				},

				// An `if` in single-statement position (`else if (false) ...`)
				// needs a statement; an empty statement is valid everywhere a
				// statement is, unlike an empty string.
				None => String::from(";"),
			};

			let Start = It.span.start as usize;

			let End = It.span.end as usize;

			self.Edits.push(Edit(self.Text, Start, End, Replacement));

			return;
		}

		walk::walk_if_statement(self, It);
	}

	fn visit_conditional_expression(&mut self, It:&ConditionalExpression<'a>) {
		if let Some(Value) = Constant(&It.test) {
			let Chosen = match Value.Truthy() {
				true => &It.consequent,

				false => &It.alternate,
			};

			let Span = Chosen.span();

			let Replacement =
				self.Text[Span.start as usize..Span.end as usize].to_string();

			let Start = It.span.start as usize;

			let End = It.span.end as usize;

			self.Edits.push(Edit(self.Text, Start, End, Replacement));

			return;
		}

		walk::walk_conditional_expression(self, It);
	}

	fn visit_logical_expression(&mut self, It:&LogicalExpression<'a>) {
		if let Some(Left) = Constant(&It.left) {
			let Picked = match It.operator {
				LogicalOperator::Or => {
					match Left.Truthy() {
						true => Some(&It.left),

						false => Some(&It.right),
					}
				},

				LogicalOperator::And => {
					match Left.Truthy() {
						true => Some(&It.right),

						false => Some(&It.left),
					}
				},

				LogicalOperator::Coalesce => {
					match matches!(Left, Const::Null | Const::Undefined) {
						true => Some(&It.right),

						false => Some(&It.left),
					}
				},
			};

			if let Some(Picked) = Picked {
				let Span = Picked.span();

				let Replacement = self.Text
					[Span.start as usize..Span.end as usize]
					.to_string();

				let Start = It.span.start as usize;

				let End = It.span.end as usize;

				self.Edits.push(Edit(self.Text, Start, End, Replacement));

				return;
			}
		}

		walk::walk_logical_expression(self, It);
	}

	fn visit_unary_expression(&mut self, It:&UnaryExpression<'a>) {
		if It.operator == UnaryOperator::LogicalNot {
			if let Some(Value) = Constant(&It.argument) {
				let Start = It.span.start as usize;

				let End = It.span.end as usize;

				self.Edits.push(Edit(
					self.Text,
					Start,
					End,
					Const::Bool(!Value.Truthy()).Text(),
				));

				return;
			}
		}

		walk::walk_unary_expression(self, It);
	}

	fn visit_binary_expression(&mut self, It:&BinaryExpression<'a>) {
		if let (Some(Left), Some(Right)) =
			(Constant(&It.left), Constant(&It.right))
		{
			let Folded = match It.operator {
				BinaryOperator::StrictEquality | BinaryOperator::Equality => {
					Some(Const::Bool(Left.Equal(&Right)))
				},

				BinaryOperator::StrictInequality
				| BinaryOperator::Inequality => Some(Const::Bool(!Left.Equal(&Right))),

				BinaryOperator::Addition => {
					match (&Left, &Right) {
						(Const::Text(A), Const::Text(B)) => {
							Some(Const::Text(format!("{A}{B}")))
						},

						(Const::Number(A), Const::Number(B)) => {
							Some(Const::Number(A + B))
						},

						_ => None,
					}
				},

				BinaryOperator::LessThan => {
					match (Left, Right) {
						(Const::Number(A), Const::Number(B)) => {
							Some(Const::Bool(A < B))
						},

						_ => None,
					}
				},

				_ => None,
			};

			if let Some(Value) = Folded {
				let Start = It.span.start as usize;

				let End = It.span.end as usize;

				self.Edits.push(Edit(self.Text, Start, End, Value.Text()));

				return;
			}
		}

		walk::walk_binary_expression(self, It);
	}
}

/// The variant the build is for: `ProductFlavor` when set, else `None`.
pub fn Variant() -> Option<String> {
	std::env::var("ProductFlavor").ok().filter(|Each| !Each.is_empty())
}

/// Build fold rules from the store's `Freeze` rows.
///
/// `Platform` and `Define` rows fold a bare import binding: `Target` names the
/// module, `Key` the export and `Value` the literal. `Product` and `Folder`
/// rows fold a member read on the product default import:
/// `product.<Key>` becomes `Value`. Other kinds (`Exclude`, `Configure`,
/// `Substitute`) belong to other families, not identifier folds.
///
/// `Variant` scopes the rows to one `Freeze` variant (`For_Variant`); `None`
/// reads every row.
///
/// The source is normalised to the import tail (`vs/base/common/platform` ->
/// `base/common/platform.js`) so a compiled relative import matches it.
///
/// # Errors
///
/// Returns the store's error message when the `Freeze` rows cannot be read.
pub fn Rules(
	Store:&std::path::Path,

	Variant:Option<&str>,
) -> Result<Vec<Rule>, String> {
	if !Store.is_file() {
		return Ok(Vec::new());
	}

	let Rows = match Variant {
		Some(Each) => Store::Freeze::For_Variant(Store, Each)?,

		None => Store::Freeze::Read(Store)?,
	};

	let mut Out:Vec<Rule> = Vec::new();

	for Each in Rows {
		match Each.Kind.as_str() {
			"Platform" | "Define" => {
				// A `Define` whose target is `global` names an ambient
				// identifier (`__DEV__`) rather than a module export.
				if Each.Kind == "Define" && Each.Target == "global" {
					Out.push(Rule {
						Export:String::new(),

						Global:Each.Key.clone(),

						Literal:Each.Value.clone(),

						Member:String::new(),

						Object:String::new(),

						Source:String::new(),
					});
				} else {
					let Source = match Each.Target.ends_with(".js") {
						true => Each.Target.clone(),

						false => format!("{}.js", Each.Target),
					};

					let Source = Source.trim_start_matches("vs/").to_string();

					Out.push(Rule {
						Export:Each.Key.clone(),

						Global:String::new(),

						Literal:Each.Value.clone(),

						Member:String::new(),

						Object:String::new(),

						Source,
					});
				}
			},

			"Product" | "Folder" => {
				Out.push(Rule {
					Export:String::from("default"),

					Global:String::new(),

					Literal:Each.Value.clone(),

					Member:Each.Key.clone(),

					Object:String::new(),

					Source:String::from("product/common/product.js"),
				});

				// The DI-injected service read: `this.productService.<Key>`.
				Out.push(Rule {
					Export:String::new(),

					Global:String::new(),

					Literal:Each.Value.clone(),

					Member:Each.Key.clone(),

					Object:String::from("this.productService"),

					Source:String::new(),
				});

				// The parameter/local holding the same service: every
				// `productService` declaration in the tree is either a DI
				// parameter or `{ ...product }`, so the field is the same.
				Out.push(Rule {
					Export:String::new(),

					Global:String::new(),

					Literal:Each.Value.clone(),

					Member:Each.Key.clone(),

					Object:String::from("productService"),

					Source:String::new(),
				});
			},

			_ => {
				continue;
			},
		}
	}

	Out.sort_by(|A, B| {
		(&A.Source, &A.Export, &A.Member, &A.Object, &A.Global, &A.Literal).cmp(
			&(
				&B.Source, &B.Export, &B.Member, &B.Object, &B.Global,
				&B.Literal,
			),
		)
	});

	Out.dedup_by(|A, B| {
		A.Source == B.Source
			&& A.Export == B.Export
			&& A.Member == B.Member
			&& A.Object == B.Object
			&& A.Global == B.Global
			&& A.Literal == B.Literal
	});

	Ok(Out)
}
