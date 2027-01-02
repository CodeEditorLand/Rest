//! # Rewrite::Shapes::Program::Configure::Configuration_Steps: the programs and shapes for the two `IConfigurationService` implementations

/// The programs and shapes for the two `IConfigurationService` implementations.
pub(crate) const Const: [Step; 1] = [Step {
	Find: Find::Method("getValue"),

	Place: Place::Before,

	Path: "Configuration/Overlay",

	Program: Configuration_Overlay,
}];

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

use crate::Rewrite::Shapes::Program::{
	Configure::Configuration_Overlay::Const as Configuration_Overlay,
	Contract::{
		Find::ContractFind as Find,
		Place::ContractPlace as Place,
		Step::ContractStepRow as Step,
	},
};
