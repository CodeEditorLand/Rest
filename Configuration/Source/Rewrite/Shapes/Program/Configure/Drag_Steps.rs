//! # Rewrite::Shapes::Program::Configure::Drag_Steps

/// The programs and shapes for the titlebar parts: one module-level program
/// that stamps the Tauri drag region as the workbench mounts its titlebar.
pub(crate) const Const:[Step; 1] = [Step {

	Find:Find::Module,

	Place:Place::Prepend,

	Path:"Drag/Titlebar",

	Program:Drag_Titlebar,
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
		Configure::Drag_Titlebar::Const as Drag_Titlebar,
		Contract::{
			Find::Enum as Find,
			Place::Enum as Place,
			Step::Struct as Step,
		},
	},
};
