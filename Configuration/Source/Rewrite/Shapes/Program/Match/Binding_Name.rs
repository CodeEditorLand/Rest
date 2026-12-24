//! # Rewrite::Shapes::Program::Match::Binding_Name


/// The binding identifier of a simple declarator.
pub(crate) fn Fn<'s>(Pattern:&'s BindingPattern<'_>) -> Option<&'s str> {
	match Pattern {
		BindingPattern::BindingIdentifier(Ident) => Some(Ident.name.as_str()),

		_ => None,
	}
}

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
