//! # Rewrite::Shapes::Program::Match::Matcher


/// The visitor that collects the spans of the nodes matching one shape.
pub(crate) struct Struct {
	/// The shape to match.
	pub(crate) Find:Find,

	/// The byte spans recorded so far.
	pub(crate) Hits:Vec<(usize, usize)>,
}

pub mod ImplVisit;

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
