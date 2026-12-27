//! # Rewrite::Shapes::Program::Match::Object_Names

/// Whether an object pattern's keys name the property.
pub(crate) fn Fn(Object:&ObjectPattern<'_>, Property:&str) -> bool {
	for Each in &Object.properties {
		match &Each.key {
			Syntactic::TypeScript::Oxc::Ast::ast::PropertyKey::StaticIdentifier(Ident) => {
				if Ident.name.as_str() == Property {
					return true;
				}
			},

			Syntactic::TypeScript::Oxc::Ast::ast::PropertyKey::StringLiteral(Text) => {
				if Text.value.as_str() == Some(Property) {
					return true;
				}
			},

			_ => {},
		}
	}

	false
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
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
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::SourceType;

use crate::Patch;
