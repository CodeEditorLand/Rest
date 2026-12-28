//! # Rewrite::Shapes::Program::Marker::Boot_Marker

/// The `Boot` marker; its presence means the programs already ran.
pub const Const:&str = Store::Foundation::Vocabulary::Marker::Boot;

use Syntactic::TypeScript::{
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
};

use Syntactic::Text::Patch as Patch;
