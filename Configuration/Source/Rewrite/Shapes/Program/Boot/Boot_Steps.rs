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

use oxc_allocator::Allocator;
use oxc_ast::ast::ArrayPatternElement;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Expression;
use oxc_ast::ast::ExpressionStatement;
use oxc_ast::ast::MemberExpression;
use oxc_ast::ast::NewExpression;
use oxc_ast::ast::ObjectPattern;
use oxc_ast::ast::VariableDeclaration;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_span::SourceType;

use crate::Patch;
use crate::Rewrite::Shapes::Program::Contract::Find::Enum as Find;
use crate::Rewrite::Shapes::Program::Contract::Place::Enum as Place;
use crate::Rewrite::Shapes::Program::Contract::Step::Struct as Step;
use crate::Rewrite::Shapes::Program::Boot::Boot_Listeners::Const as Boot_Listeners;
use crate::Rewrite::Shapes::Program::Boot::Boot_ResolveConfig::Const as Boot_ResolveConfig;
use crate::Rewrite::Shapes::Program::Boot::Boot_Backfill::Const as Boot_Backfill;
use crate::Rewrite::Shapes::Program::Boot::Boot_ImportModule::Const as Boot_ImportModule;
use crate::Rewrite::Shapes::Program::Boot::Boot_ImportDone::Const as Boot_ImportDone;
use crate::Rewrite::Shapes::Program::Boot::Boot_Main::Const as Boot_Main;
