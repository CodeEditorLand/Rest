//! # Rewrite::Shapes::Program::Boot::Apply_Boot: apply the `Boot` programs to the loader's module, after the loader rewrite

/// Apply the `Boot` programs to the loader's module, after the loader rewrite.
pub fn Fn(Text: &str) -> Effect {
	Effect::Of("boot", Sibling_Fn(Text, Boot_Marker, Boot()))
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

use crate::Rewrite::Shapes::Program::{
	Boot::Boot::Fn as Boot,
	Contract::Effect::ContractEffectEnum as Effect,
	Fn as Sibling_Fn,
	Marker::Boot_Marker::Const as Boot_Marker,
};
