//! # Rewrite::Shapes::Program::Match::Binding_Name: the binding identifier of a simple declarator

/// The binding identifier of a simple declarator.
pub(crate) fn Fn<'s>(Pattern: &'s BindingPattern<'_>) -> Option<&'s str> {
	match Pattern {
		BindingPattern::BindingIdentifier(Ident) => Some(Ident.name.as_str()),

		_ => None,
	}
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
