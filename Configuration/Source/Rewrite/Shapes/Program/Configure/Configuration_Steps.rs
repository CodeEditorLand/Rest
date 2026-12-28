//! # Rewrite::Shapes::Program::Configure::Configuration_Steps

/// The programs and shapes for the two `IConfigurationService` implementations.
pub(crate) const Const:[Step; 1] = [Step {

	Find:Find::Method("getValue"),

	Place:Place::Before,

	Path:"Configuration/Overlay",

	Program:Configuration_Overlay,
}];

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

use crate::{
	Rewrite::Shapes::Program::{
		Configure::Configuration_Overlay::Const as Configuration_Overlay,
		Contract::{
			Find::Enum as Find,
			Place::Enum as Place,
			Step::Struct as Step,
		},
	},
};

use Syntactic::Text::Patch as Patch;
