//! # Rewrite::Shapes::Program::Marker::Configuration_Marker: the `Configuration` marker; its presence means the program already ran

/// The `Configuration` marker; its presence means the program already ran.
pub const Const: &str =
	Store::Foundation::Vocabulary::Marker::Override_Config::Const;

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
