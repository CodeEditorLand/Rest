//! # Rewrite::Shapes::Program::Contract::Find

use oxc_allocator::Allocator;
use oxc_ast::ast::ArrayPatternElement;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Expression;
use oxc_ast::ast::ExpressionStatement;
use oxc_ast::ast::MemberExpression;
use oxc_ast::ast::NewExpression;
use oxc_ast::ast::ObjectPattern;
use oxc_ast::ast::VariableDeclaration;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_span::SourceType;

use crate::Patch;


/// What the compiler looks for: one AST shape named by identifiers.
#[derive(Debug, Clone, Copy)]
pub enum Enum {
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
