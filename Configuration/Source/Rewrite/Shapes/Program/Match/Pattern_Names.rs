//! # Rewrite::Shapes::Program::Match::Pattern_Names


/// Whether a destructuring pattern names the property at any depth.
pub(crate) fn Fn(Pattern:&BindingPattern<'_>, Property:&str) -> bool {
	match Pattern {
		BindingPattern::ObjectPattern(Object) => Object_Names(Object, Property),

		BindingPattern::ArrayPattern(Array) => {
			for Element in &Array.elements {
				let Element = match Element {
					ArrayPatternElement::Elision(_) => continue,

					_ => Element,
				};

				if let ArrayPatternElement::ObjectPattern(Object) = Element {
					if Object_Names(Object, Property) {
						return true;
					}
				}
			}

			false
		},

		_ => false,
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
use crate::Rewrite::Shapes::Program::Match::Object_Names::Fn as Object_Names;
