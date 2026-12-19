//! # StaticBlock: the class's own name, inside its static block
//!
//! ## Contract
//!
//! - `Marker: &str`: the comment `/* __LAND_STATIC_BLOCK_SELF_REF__ */`
//!   prepended to a rewritten module.
//! - `Outcome`: what one rewrite did - `Rewritten(<Text>)`, `AlreadyPresent` or
//!   `Absent`.
//! - `Fn(<Text>) -> Result<Outcome, Vec<String>>`: parses `<Text>` with OXC,
//!   resolves each identifier inside a class's static block to the class's own
//!   symbol, and replaces a reference to the class with `this`.
//! - `MUST NOT` rewrite a reference inside a nested non-arrow function: there
//!   `this` is that function's receiver (mechanism: `Refs::visit_function` does
//!   not descend).
//! - `MUST` rewrite a reference inside an arrow function: an arrow inherits the
//!   enclosing `this` (mechanism: only `Function` nodes stop descent).
//! - `MUST NOT` rewrite a second time: a text already carrying `Marker` answers
//!   `AlreadyPresent` (mechanism: `Text.contains(Marker)`).
//! - Refuses a parse error as `Err`, and a reference span outside the source as
//!   `Err` (mechanism: `Result<_, Vec<String>>`).
//!
//! ## Limits
//!
//! - Scans top-level `ClassDeclaration` statements only; a class expression or
//!   a nested class is not visited.
//! - A reference is matched by resolved symbol, so a binding that shadows the
//!   class name is not the class.
//! - Does not rewrite `super` or `new.target`; only the class name becomes
//!   `this`.
//!
//! Cohesive mechanism: `Marker`, `Outcome` and `Fn` are one rewrite - the
//! marker is the idempotence evidence `Fn` tests, and `Outcome` is its result.
//!
//! Implementation detail: `Refs` collects the reference spans, and `Shadowed`
//! is a lexical shadowing check that `Fn` does not consult.

use oxc_allocator::Allocator;
use oxc_ast::ast::{ClassElement, Expression, Statement};
use oxc_ast_visit::{Visit, walk::walk_expression};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};

use crate::Patch;

/// The marker the rewritten module carries at its head.
pub const Marker:&str = "/* __LAND_STATIC_BLOCK_SELF_REF__ */";

/// What one rewrite did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
	/// The module with the references rewritten.
	Rewritten(String),

	/// The marker was already present.
	AlreadyPresent,

	/// No static block referred to its own class.
	Absent,
}

/// Collects the spans of class-name references inside one static block.
struct Refs<'a> {
	/// The class name a reference must spell.
	Name:&'a str,

	/// The class's resolved symbol, when the class has one.
	Symbol:Option<oxc_semantic::SymbolId>,

	/// The semantic scoping that resolves each reference id.
	Scoping:&'a oxc_semantic::Scoping,

	/// The byte spans of the references found so far.
	Found:Vec<(usize, usize)>,
}

impl<'a, 'ast> Visit<'ast> for Refs<'a> {
	fn visit_expression(&mut self, Node:&Expression<'ast>) {
		match Node {
			Expression::Identifier(Each) => {
				let Name = Each.name.as_str();

				let Resolved = Each.reference_id.get().and_then(|Each| {
					self.Scoping.get_reference(Each).symbol_id()
				});

				let Matches = Name == self.Name
					&& self.Symbol.is_some()
					&& Resolved == self.Symbol;

				match Matches {
					true => {
						let Span = Each.span();

						self.Found
							.push((Span.start as usize, Span.end as usize));
					},

					false => {},
				}
			},

			_ => {},
		}

		walk_expression(self, Node);
	}

	fn visit_function(
		&mut self,

		_Node:&oxc_ast::ast::Function<'ast>,

		_Flags:oxc_syntax::scope::ScopeFlags,
	) {
		// A nested function has its own `this`; do not descend.
	}
}

/// The names the block itself declares.
///
/// A binding declared in the block shadows the class name for the whole block,
/// so a reference spelled like the class is not the class. This is a lexical
/// check, not resolved identity: it covers the block's own statement list, and
/// a name introduced by a destructuring pattern or a `catch` parameter is not
/// yet seen. `Fn` does not consult it: references are matched by resolved
/// symbol through `Scoping`.
fn Shadowed(Body:&[Statement]) -> bbtree::unsync::BBTreeSet<String> {
	let mut Names:bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	for Each in Body {
		match Each {
			Statement::VariableDeclaration(Each) => {
				for Declarator in &Each.declarations {
					match &Declarator.id {
						oxc_ast::ast::BindingPattern::BindingIdentifier(
							Each,
						) => {
							Names.insert(Each.name.to_string());
						},

						_ => {},
					}
				}
			},

			Statement::ClassDeclaration(Each) => {
				match &Each.id {
					Some(Each) => {
						Names.insert(Each.name.to_string());
					},

					None => {},
				}
			},

			Statement::FunctionDeclaration(Each) => {
				match &Each.id {
					Some(Each) => {
						Names.insert(Each.name.to_string());
					},

					None => {},
				}
			},

			_ => {},
		}
	}

	Names
}

/// Rewrite the class's self-references inside its static blocks.
///
/// # Errors
///
/// Returns the parser diagnostics when `<Text>` does not parse, and one
/// message when a found span lies outside the source or `Patch::Fn` refuses
/// the edit.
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

	let Errors:Vec<String> = R!(Texted_List(Return.diagnostics));

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let Semantic =
		oxc_semantic::SemanticBuilder::new().build(&Return.program).semantic;

	let Scoping = Semantic.scoping();

	let mut Found:Vec<(usize, usize)> = Vec::new();

	for Each in &Return.program.body {
		let Class = match Each {
			Statement::ClassDeclaration(Each) => Each,

			_ => {
				continue;
			},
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

	let mut Edits:Vec<Patch::Edit> = Vec::new();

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

		Edits.push(Patch::Edit {
			End,

			Expected,

			Replacement:"this".to_string(),

			Start,
		});
	}

	match Patch::Fn(Text, &Edits) {
		Ok(Each) => Ok(Outcome::Rewritten(format!("{}\n{}", Marker, Each))),

		Err(Cause) => Err(vec![format!("{:?}", Cause)]),
	}
}
