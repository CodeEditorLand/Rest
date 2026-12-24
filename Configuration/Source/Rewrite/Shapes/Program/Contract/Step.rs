//! # Rewrite::Shapes::Program::Contract::Step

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
use crate::Rewrite::Shapes::Program::Contract::Find::Enum as Find;
use crate::Rewrite::Shapes::Program::Contract::Place::Enum as Place;


/// One program and where it goes.
#[derive(Debug, Clone, Copy)]
pub struct Struct {
	/// The shape to match.
	pub Find:Find,

	/// Where the program goes relative to the match.
	pub Place:Place,

	/// The path of the program under `Program/` (the live copy's key).
	pub Path:&'static str,

	/// The embedded program source to place (fallback when no live copy).
	pub Program:&'static str,
}
