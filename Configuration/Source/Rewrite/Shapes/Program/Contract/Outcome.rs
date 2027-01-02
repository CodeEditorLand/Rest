//! # Rewrite::Shapes::Program::Contract::Outcome: what one application did

/// What one application did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContractOutcomeEnumType {
	/// The programs were placed.
	Rewritten(String),

	/// The marker was already present.
	AlreadyPresent,

	/// The shape matched nothing.
	Absent(String),

	/// The shape matched more than once.
	Ambiguous(String, usize),

	/// The module did not parse or the edit set was refused.
	Refused(String),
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
