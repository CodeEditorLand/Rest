//! # Rewrite::Shapes::Program::Configure::Drag_Steps

/// The programs and shapes for the titlebar parts: one module-level program
/// that stamps the Tauri drag region as the workbench mounts its titlebar.
pub(crate) const Const:[Step; 1] = [Step {

	Find:Find::Module,

	Place:Place::Prepend,

	Path:"Drag/Titlebar",

	Program:Drag_Titlebar,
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
		Configure::Drag_Titlebar::Const as Drag_Titlebar,
		Contract::{
			Find::Enum as Find,
			Place::Enum as Place,
			Step::Struct as Step,
		},
	},
};

use Syntactic::Text::Patch as Patch;
