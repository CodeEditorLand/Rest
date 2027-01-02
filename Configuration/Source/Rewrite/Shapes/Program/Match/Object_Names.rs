//! # Rewrite::Shapes::Program::Match::Object_Names: whether an object pattern's keys name the property

/// Whether an object pattern's keys name the property.
pub(crate) fn Fn(Object: &ObjectPattern<'_>, Property: &str) -> bool {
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
