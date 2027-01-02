//! # Rewrite::Shapes::Program::Marker::Boot_Marker: the `Boot` marker; its presence means the programs already ran

/// The `Boot` marker; its presence means the programs already ran.
pub const Const: &str = Store::Foundation::Vocabulary::Marker::Boot::Const;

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
