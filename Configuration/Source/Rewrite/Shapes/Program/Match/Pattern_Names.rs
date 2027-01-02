//! # Rewrite::Shapes::Program::Match::Pattern_Names: whether a destructuring pattern names the property at any depth

/// Whether a destructuring pattern names the property at any depth.
pub(crate) fn Fn(Pattern: &BindingPattern<'_>, Property: &str) -> bool {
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

use crate::Rewrite::Shapes::Program::Match::Object_Names::Fn as Object_Names;
