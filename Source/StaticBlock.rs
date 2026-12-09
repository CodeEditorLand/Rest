//! # StaticBlock: the class's own name, inside its static block
//!
//! ## What this is
//!
//! Inside a class's static initialisation block, a reference to the class by
//! name is replaced with `this`. References inside a nested non-arrow function
//! are left alone, because there `this` is that function's receiver.
//!
//! ## Why it exists
//!
//! The transform this replaces reimplemented the whole analysis by hand -
//! skipping comments and strings, finding class bodies, matching braces,
//! tracking nested scopes - to do what the parser already knows. The class
//! name, the static block and the reference are AST facts; only the receiver
//! rule is a decision, and it is one line here.
//!
//! ## What it refuses
//!
//! - A reference inside a nested function: left alone, because replacing it
//!   would change the receiver.
//! - A class without a static block: `Absent`.
//! - A second rewrite: the marker is the evidence.
//! - A parse with errors: the diagnostics are returned.
//!
//! Implementation detail: arrow functions are *not* skipped - they inherit the
//! enclosing `this`, so a reference inside one is still the class's. Only
//! `Function` nodes introduce a new receiver.

use oxc_allocator::Allocator;
use oxc_ast::ast::{ClassElement, Expression, Statement};
use oxc_ast_visit::{Visit, walk::walk_expression};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};

use crate::Patch;

/// The marker the rewritten module carries.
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
	Name:&'a str,

	Symbol:Option<oxc_semantic::SymbolId>,

	Scoping:&'a oxc_semantic::Scoping,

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
/// yet seen.
fn Shadowed(Body:&[Statement]) -> std::collections::BTreeSet<String> {
	let mut Names:std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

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
				let mut Refs = Refs { Name, Symbol, Scoping, Found:Vec::new() };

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
			Start,

			End,

			Expected,

			Replacement:"this".to_string(),
		});
	}

	match Patch::Fn(Text, &Edits) {
		Ok(Each) => Ok(Outcome::Rewritten(format!("{}\n{}", Marker, Each))),

		Err(Cause) => Err(vec![format!("{:?}", Cause)]),
	}
}
