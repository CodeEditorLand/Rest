//! # Rewrite::Shapes::Program::Worker::Worker_Classic_Bootstrap


/// The classic-worker bootstrap for one entry and script list (from
/// `Worker/ClassicBootstrap.ts`).
pub fn Fn(Entry:&str, Scripts:&[String]) -> String {
	let Lines = Script_Lines(
		&Live("Worker/ClassicImport", Worker_Classic_Import_Program),
		Entry,
		Scripts,
	);

	Fill_Scripts(
		&Live("Worker/ClassicBootstrap", Program!("Worker/ClassicBootstrap")),
		&Lines,
	)
}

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
use crate::Rewrite::Shapes::Program::Boot::Live::Fn as Live;
use crate::Rewrite::Shapes::Program::Worker::Worker_Classic_Import_Program::Const as Worker_Classic_Import_Program;
use crate::Rewrite::Shapes::Program::Render::Script_Lines::Fn as Script_Lines;
use crate::Rewrite::Shapes::Program::Render::Fill_Scripts::Fn as Fill_Scripts;
use crate::Rewrite::Shapes::Program::Program;
