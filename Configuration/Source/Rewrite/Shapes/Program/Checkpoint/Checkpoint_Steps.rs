//! # Rewrite::Shapes::Program::Checkpoint::Checkpoint_Steps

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
use crate::Rewrite::Shapes::Program::Checkpoint::Checkpoint_CP1::Const as Checkpoint_CP1;
use crate::Rewrite::Shapes::Program::Checkpoint::Checkpoint_CP2::Const as Checkpoint_CP2;
use crate::Rewrite::Shapes::Program::Checkpoint::Checkpoint_CP3::Const as Checkpoint_CP3;
use crate::Rewrite::Shapes::Program::Checkpoint::Checkpoint_CP4::Const as Checkpoint_CP4;
use crate::Rewrite::Shapes::Program::Checkpoint::Checkpoint_PromiseAll::Const as Checkpoint_PromiseAll;
use crate::Rewrite::Shapes::Program::Checkpoint::Checkpoint_Workbench::Const as Checkpoint_Workbench;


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
