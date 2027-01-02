//! # Rewrite::Shapes::Program::Render::Strip_Header: drop the leading comment header of a compiled program

/// Drop the leading comment header of a compiled program.
///
/// The start of the first real token comes from the OXC parse: a hashbang,
/// directive, or first body statement. Comments are trivia and are never
/// scanned by hand; a comment-only program returns the empty slice. A program
/// that does not parse is returned with only leading whitespace removed.
pub(crate) fn Fn(Program: &str) -> &str {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Program,
		SourceType::ts().with_commonjs(true),
	);

	if Parsed.diagnostics.has_errors() {
		return Program.trim_start();
	}

	Program
		.get(
			if let Some(Each) = Parsed.program.hashbang.as_ref() {
				Each.span.start as usize
			} else if let Some(Each) = Parsed.program.directives.first() {
				Each.span.start as usize
			} else if let Some(Each) = Parsed.program.body.first() {
				Each.span().start as usize
			} else {
				return "";
			}..,
		)
		.unwrap_or(Program)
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
			GetSpan,
			SourceType,
		},
		Traverse::{Visit, walk},
	},
};
