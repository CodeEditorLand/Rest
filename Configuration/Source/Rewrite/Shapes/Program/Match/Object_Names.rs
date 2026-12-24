//! # Rewrite::Shapes::Program::Match::Object_Names


/// Whether an object pattern's keys name the property.
pub(crate) fn Fn(Object:&ObjectPattern<'_>, Property:&str) -> bool {
	for Each in &Object.properties {
		match &Each.key {
			oxc_ast::ast::PropertyKey::StaticIdentifier(Ident) => {
				if Ident.name.as_str() == Property {
					return true;
				}
			},

			oxc_ast::ast::PropertyKey::StringLiteral(Text) => {
				if Text.value.as_str() == Some(Property) {
					return true;
				}
			},

			_ => {},
		}
	}

	false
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
