//! # Rewrite::Shapes::Program::Configure::Drag_Steps: the programs and shapes for the titlebar parts: a module-level program that stamps the Tauri drag region as the workbench mounts its titlebar

/// The programs and shapes for the titlebar parts: one module-level program
/// that stamps the Tauri drag region as the workbench mounts its titlebar.
pub(crate) const Const: [Step; 1] = [Step {
	Find: Find::Module,

	Place: Place::Prepend,

	Path: "Drag/Titlebar",

	Program: Drag_Titlebar,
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
	Configure::Drag_Titlebar::Const as Drag_Titlebar,
	Contract::{
		Find::ContractFind as Find,
		Place::ContractPlace as Place,
		Step::ContractStepRow as Step,
	},
};
