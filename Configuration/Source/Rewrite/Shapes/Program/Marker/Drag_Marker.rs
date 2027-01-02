//! # Rewrite::Shapes::Program::Marker::Drag_Marker: the `Drag` marker; its presence means the program already ran

/// The `Drag` marker; its presence means the program already ran.
pub const Const: &str =
	Store::Foundation::Vocabulary::Marker::Titlebar_Drag::Const;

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
