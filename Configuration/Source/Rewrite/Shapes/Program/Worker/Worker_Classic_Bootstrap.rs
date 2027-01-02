//! # Rewrite::Shapes::Program::Worker::Worker_Classic_Bootstrap: the classic-worker bootstrap for one entry and script list (from `Worker/ClassicBootstrap.ts`)

/// The classic-worker bootstrap for one entry and script list (from
/// `Worker/ClassicBootstrap.ts`).
pub fn Fn(Entry: &str, Scripts: &[String]) -> String {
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
	Worker::Worker_Classic_Import_Program::Const as Worker_Classic_Import_Program,
};
