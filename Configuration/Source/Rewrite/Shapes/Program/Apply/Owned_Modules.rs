//! # Rewrite::Shapes::Program::Apply::Owned_Modules: the tree-relative modules the program sets own (the one table `Apply` reads), for a live watch to recompile from source before realising

/// The tree-relative modules the program sets own (the one table `Apply`
/// reads), for a live watch to recompile from source before realising.
pub fn Fn() -> Vec<String> {
	Sets.iter().map(|(Suffix, ..)| format!("vs/{Suffix}")).collect()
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

use crate::Rewrite::Shapes::Program::Contract::Sets::Const as Sets;
