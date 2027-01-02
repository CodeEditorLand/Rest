//! # Rewrite::Shapes::Program::Contract::Placeholder: the placeholder a template program uses for the matched source text

/// The placeholder a template program uses for the matched source text.
pub const Const: &str =
	Store::Foundation::Vocabulary::Marker::Program_Anchor::Const;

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
