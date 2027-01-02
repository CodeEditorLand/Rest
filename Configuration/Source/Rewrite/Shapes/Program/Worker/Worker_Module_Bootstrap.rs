//! # Rewrite::Shapes::Program::Worker::Worker_Module_Bootstrap: the module-worker bootstrap for one entry and script list (from `Worker/ModuleBootstrap.ts`)

/// The module-worker bootstrap for one entry and script list (from
/// `Worker/ModuleBootstrap.ts`).
pub fn Fn(Entry: &str, Scripts: &[String]) -> String {
	let Lines = Script_Lines(
		&Live("Worker/ModuleImport", Program!("Worker/ModuleImport")),
		Entry,
		Scripts,
	);

	Fill_Scripts(
		&Live("Worker/ModuleBootstrap", Program!("Worker/ModuleBootstrap")),
		&Lines,
	)
}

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
	Boot::Live::Fn as Live,
	Program,
	Render::{
		Fill_Scripts::Fn as Fill_Scripts,
		Script_Lines::Fn as Script_Lines,
	},
};
