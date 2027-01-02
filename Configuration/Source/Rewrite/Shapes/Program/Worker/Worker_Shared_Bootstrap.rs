//! # Rewrite::Shapes::Program::Worker::Worker_Shared_Bootstrap: the shared-worker bootstrap for one entry (from `Worker/SharedBootstrap.ts`)

/// The shared-worker bootstrap for one entry (from
/// `Worker/SharedBootstrap.ts`).
pub fn Fn(Entry: &str) -> String {
	let Lines = Script_Lines(
		&Live("Worker/ClassicImport", Worker_Classic_Import_Program),
		Entry,
		&[],
	);

	Fill_Scripts(
		&Live("Worker/SharedBootstrap", Program!("Worker/SharedBootstrap")),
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
