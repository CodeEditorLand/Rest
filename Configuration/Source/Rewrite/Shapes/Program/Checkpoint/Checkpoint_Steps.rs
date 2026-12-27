//! # Rewrite::Shapes::Program::Checkpoint::Checkpoint_Steps

/// The programs and shapes for
/// `workbench/electron-browser/desktop.main.js`.
pub(crate) const Const:[Step; 6] = [
	Step {
		Find:Find::New_Expression("ElectronIPCMainProcessService"),

		Place:Place::Wrap,

		Path:"Checkpoint/ElectronIPCMainProcessService",

		Program:Checkpoint_CP1,
	},
	Step {
		Find:Find::New_Expression("NativeWorkbenchEnvironmentService"),

		Place:Place::Wrap,

		Path:"Checkpoint/NativeWorkbenchEnvironmentService",

		Program:Checkpoint_CP2,
	},
	Step {
		Find:Find::New_Expression("SharedProcessService"),

		Place:Place::Wrap,

		Path:"Checkpoint/SharedProcessService",

		Program:Checkpoint_CP3,
	},
	Step {
		Find:Find::New_Expression("FileService"),

		Place:Place::Wrap,

		Path:"Checkpoint/FileService",

		Program:Checkpoint_CP4,
	},
	Step {
		Find:Find::Variable_Promise("agentsModeService"),

		Place:Place::Before,

		Path:"Checkpoint/PromiseAll",

		Program:Checkpoint_PromiseAll,
	},
	Step {
		Find:Find::Variable_New("workbench", "Workbench"),

		Place:Place::Before,

		Path:"Checkpoint/Workbench",

		Program:Checkpoint_Workbench,
	},
];

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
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
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::SourceType;

use crate::{
	Patch,
	Rewrite::Shapes::Program::{
		Checkpoint::{
			Checkpoint_CP1::Const as Checkpoint_CP1,
			Checkpoint_CP2::Const as Checkpoint_CP2,
			Checkpoint_CP3::Const as Checkpoint_CP3,
			Checkpoint_CP4::Const as Checkpoint_CP4,
			Checkpoint_PromiseAll::Const as Checkpoint_PromiseAll,
			Checkpoint_Workbench::Const as Checkpoint_Workbench,
		},
		Contract::{
			Find::Enum as Find,
			Place::Enum as Place,
			Step::Struct as Step,
		},
	},
};
