//! # Rewrite::Shapes::Program::Contract::Find: what the compiler looks for: one AST shape named by identifiers

/// What the compiler looks for: one AST shape named by identifiers.
#[derive(Debug, Clone, Copy)]
pub enum ContractFind {
	/// The whole module (for `Prepend`).
	Module,

	/// `new <Callee>(...)`.
	New_Expression(&'static str),

	/// `<Callee>(...);` as an expression statement.
	Call_Statement(&'static str),

	/// `<Object>.<Property>(...);` as an expression statement.
	Member_Call_Statement(&'static str, &'static str),

	/// `const <Name> = await <Callee>(...);`.
	Variable_Await_Call(&'static str, &'static str),

	/// `const <Name> = await import(...);`.
	Variable_Await_Import(&'static str),

	/// `const <Name> = new <Callee>(...);`.
	Variable_New(&'static str, &'static str),

	/// A destructuring declaration naming `<Property>` from
	/// `await Promise.all(...)`.
	Variable_Promise(&'static str),

	/// A class method whose key is the identifier (`store(...) { ... }`).
	Method(&'static str),
}

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{
				ArrayPatternElement,
				BindingPattern,
				CallExpression,
				Expression,
				ExpressionStatement,
				MemberExpression,
				NewExpression,
				ObjectPattern,
				VariableDeclaration,
			},
			SourceType,
		},
		Traverse::{Visit, walk},
	},
};
