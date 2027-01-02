//! # Rewrite::Shapes::Program::Contract::Effect: what a program set asks its caller to do

/// What a program set asks its caller to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContractEffectEnum {
	/// The programs were placed; the module's new text.
	Rewritten(String),

	/// The marker was already present; the module is correct as is.
	Satisfied,

	/// The set could not be applied; the reason, named.
	Refused(String),
}

pub mod Of;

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
