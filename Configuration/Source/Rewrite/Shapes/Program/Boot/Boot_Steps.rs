//! # Rewrite::Shapes::Program::Boot::Boot_Steps

/// The programs and shapes for `code/electron-browser/workbench/workbench.js`.
pub(crate) const Const:[Step; 6] = [
	Step {
		Find:Find::Module,

		Place:Place::Prepend,

		Path:"Boot/Listeners",

		Program:Boot_Listeners,
	},
	Step {
		Find:Find::Variable_Await_Call(
			"configuration",
			"resolveWindowConfiguration",
		),

		Place:Place::Before,

		Path:"Boot/ResolveConfig",

		Program:Boot_ResolveConfig,
	},
	Step {
		Find:Find::Call_Statement("setupNLS"),

		Place:Place::Before,

		Path:"Boot/Backfill",

		Program:Boot_Backfill,
	},
	Step {
		Find:Find::Variable_Await_Import("result"),

		Place:Place::Before,

		Path:"Boot/ImportModule",

		Program:Boot_ImportModule,
	},
	Step {
		Find:Find::Variable_Await_Import("result"),

		Place:Place::After,

		Path:"Boot/ImportDone",

		Program:Boot_ImportDone,
	},
	Step {
		Find:Find::Member_Call_Statement("result", "main"),

		Place:Place::Replace,

		Path:"Boot/Main",

		Program:Boot_Main,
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
		Boot::{
			Boot_Backfill::Const as Boot_Backfill,
			Boot_ImportDone::Const as Boot_ImportDone,
			Boot_ImportModule::Const as Boot_ImportModule,
			Boot_Listeners::Const as Boot_Listeners,
			Boot_Main::Const as Boot_Main,
			Boot_ResolveConfig::Const as Boot_ResolveConfig,
		},
		Contract::{
			Find::Enum as Find,
			Place::Enum as Place,
			Step::Struct as Step,
		},
	},
};
