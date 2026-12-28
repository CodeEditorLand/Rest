//! # Rewrite::Shapes::Program::Contract::Placeholder

/// The placeholder a template program uses for the matched source text.
pub const Const:&str = Store::Foundation::Vocabulary::Marker::Program_Anchor;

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
