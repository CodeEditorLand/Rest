//! # Rewrite::Shapes::Program::Configure::Drag_Steps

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
use crate::Rewrite::Shapes::Program::Configure::Drag_Titlebar::Const as Drag_Titlebar;


/// The programs and shapes for the titlebar parts: one module-level program
/// that stamps the Tauri drag region as the workbench mounts its titlebar.
pub(crate) const Const:[Step; 1] = [Step {
	Find:Find::Module,

	Place:Place::Prepend,

	Path:"Drag/Titlebar",

	Program:Drag_Titlebar,
}];
