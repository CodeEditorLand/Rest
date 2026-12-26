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

use oxc_ast::ast::{
	ArrayPatternElement,
	BindingPattern,
	CallExpression,
	Expression,
	ExpressionStatement,
	MemberExpression,
	NewExpression,
	ObjectPattern,
	VariableDeclaration,
};

use oxc_ast_visit::{Visit, walk};

use oxc_span::SourceType;

use crate::Patch;
