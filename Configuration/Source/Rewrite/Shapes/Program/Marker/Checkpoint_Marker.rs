//! # Rewrite::Shapes::Program::Marker::Checkpoint_Marker: the `Checkpoint` marker; its presence means the programs already ran

/// The `Checkpoint` marker; its presence means the programs already ran.
pub const Const: &str =
	Store::Foundation::Vocabulary::Marker::Checkpoint::Const;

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
