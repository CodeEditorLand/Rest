//! # Rewrite::Shapes::Program::Render::Render: render one program expression: substitute the anchor and named values, then drop the trailing `;` a statement program carries so it can stand in expression position

/// Render one program expression: substitute the anchor and named values, then
/// drop the trailing `;` a statement program carries so it can stand in an
/// expression position.
///
/// The rendered fragment is parsed with OXC and the first expression
/// statement's expression span is returned. A chain fragment (`Anchor` empty,
/// so the program starts with `.replace(...)` / `.then(...)`) is not a
/// standalone expression; that fragment keeps the rendered text with only the
/// trailing whitespace and `;` removed.
pub fn Fn(Program: &str, Anchor: &str, Values: &[(&str, &str)]) -> String {
	let Rendered = Render_Program(Program, Anchor, Values);

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		&Rendered,
		SourceType::ts().with_commonjs(true),
	);

	if !Parsed.diagnostics.has_errors() {
		if let Some(Syntactic::TypeScript::Oxc::Ast::ast::Statement::ExpressionStatement(Each)) =
			Parsed.program.body.first()

		{
			let Span = Each.expression.span();

			if let Some(Slice) =
				Rendered.get(Span.start as usize..Span.end as usize)

			{
				return Slice.to_string();
			}
		}
	}

	Rendered.trim_end().trim_end_matches(';').to_string()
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

use crate::Rewrite::Shapes::Program::Render::Render_Program::Fn as Render_Program;
