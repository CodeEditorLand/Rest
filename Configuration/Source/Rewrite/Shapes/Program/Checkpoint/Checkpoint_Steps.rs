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


/// The programs and shapes for
/// `workbench/electron-browser/desktop.main.js`.
pub(crate) const Const:[Step; 6] = [
	Step {
		Find:Find::New_Expression("ElectronIPCMainProcessService"),

		Place:Place::Wrap,

		Path:"Checkpoint/ElectronIPCMainProcessService",

		Program:Checkpoint_CP1,
	}
