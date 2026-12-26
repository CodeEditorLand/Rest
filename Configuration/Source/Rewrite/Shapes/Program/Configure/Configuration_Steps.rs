//! # Rewrite::Shapes::Program::Configure::Configuration_Steps

/// The programs and shapes for the two `IConfigurationService` implementations.
pub(crate) const Const:[Step; 1] = [Step {

	Find:Find::Method("getValue"),

	Place:Place::Before,

	Path:"Configuration/Overlay",

	Program:Configuration_Overlay,
}];

use oxc_allocator::Allocator;

use oxc_ast::ast::{
	ArrayPatternElement,
	BindingPattern,
	CallExpression,
	Expression,
	ExpressionStatement,
	MemberExpression,
	NewExpression,
	ObjectPattern,
	VariableDeclaration,
};

use oxc_ast_visit::{Visit, walk};

use oxc_span::SourceType;

use crate::{
	Patch,
	Rewrite::Shapes::Program::{
		Configure::Configuration_Overlay::Const as Configuration_Overlay,
		Contract::{
			Find::Enum as Find,
			Place::Enum as Place,
			Step::Struct as Step,
		},
	},
};
