//! # Rewrite::Shapes::Program::Marker::Drag_Marker

/// The `Drag` marker; its presence means the program already ran.
pub const Const:&str = Store::Foundation::Vocabulary::Marker::Titlebar_Drag;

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
