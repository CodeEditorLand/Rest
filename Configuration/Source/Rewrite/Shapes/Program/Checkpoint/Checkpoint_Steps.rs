//! # Rewrite::Shapes::Program::Checkpoint::Checkpoint_Steps: the programs and shapes for `workbench/electron-browser/desktop.main.js`

/// The programs and shapes for
/// `workbench/electron-browser/desktop.main.js`.
pub(crate) const Const: [Step; 6] = [
	Step {
		Find: Find::New_Expression("ElectronIPCMainProcessService"),

		Place: Place::Wrap,

		Path: "Checkpoint/ElectronIPCMainProcessService",

		Program: Checkpoint_CP1,
	},
	Step {
		Find: Find::New_Expression("NativeWorkbenchEnvironmentService"),

		Place: Place::Wrap,

		Path: "Checkpoint/NativeWorkbenchEnvironmentService",

		Program: Checkpoint_CP2,
	},
	Step {
		Find: Find::New_Expression("SharedProcessService"),

		Place: Place::Wrap,

		Path: "Checkpoint/SharedProcessService",

		Program: Checkpoint_CP3,
	},
	Step {
		Find: Find::New_Expression("FileService"),

		Place: Place::Wrap,

		Path: "Checkpoint/FileService",

		Program: Checkpoint_CP4,
	},
	Step {
		Find: Find::Variable_Promise("agentsModeService"),

		Place: Place::Before,

		Path: "Checkpoint/PromiseAll",

		Program: Checkpoint_PromiseAll,
	},
	Step {
		Find: Find::Variable_New("workbench", "Workbench"),

		Place: Place::Before,

		Path: "Checkpoint/Workbench",

		Program: Checkpoint_Workbench,
	},
];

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
	Checkpoint::{
		Checkpoint_CP1::Const as Checkpoint_CP1,
		Checkpoint_CP2::Const as Checkpoint_CP2,
		Checkpoint_CP3::Const as Checkpoint_CP3,
		Checkpoint_CP4::Const as Checkpoint_CP4,
		Checkpoint_PromiseAll::Const as Checkpoint_PromiseAll,
		Checkpoint_Workbench::Const as Checkpoint_Workbench,
	},
	Contract::{
		Find::ContractFind as Find,
		Place::ContractPlace as Place,
		Step::ContractStepRow as Step,
	},
};
