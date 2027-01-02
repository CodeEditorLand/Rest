//! # Rewrite::Shapes::Program::Marker::Enablement_Marker: the `Enablement` marker; its presence means the programs already ran

/// The `Enablement` marker; its presence means the programs already ran.
pub const Const: &str =
	Store::Foundation::Vocabulary::Marker::Enablement::Const;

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
