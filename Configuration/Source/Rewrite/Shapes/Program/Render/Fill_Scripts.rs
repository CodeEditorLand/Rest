//! # Rewrite::Shapes::Program::Render::Fill_Scripts

/// Substitute the script lines for the bootstrap's `__LAND_SCRIPTS__`
/// placeholder.
///
/// The placeholder is a standalone expression statement in the compiled
/// bootstrap; its AST span is replaced with the rendered script lines. The
/// surrounding template text is preserved byte for byte.
pub(crate) fn Fn(Program:&str, Lines:&str) -> String {
	let Text = Program.trim_end();

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Text,
		SourceType::ts().with_commonjs(true),
	);

	if Parsed.diagnostics.has_errors() {
		return Text.to_string();
	}

	let mut Finder = Finder { Found:None };

	Finder.visit_program(&Parsed.program);

	let Some((Start, End)) = Finder.Found else {
		return Text.to_string();
	};

	let Some(Expected) = Text.get(Start..End) else {
		return Text.to_string();
	};

	match Patch::Fn::Fn(
		Text,
		&[Patch::Edit::Struct {
			End,

			Expected:Expected.to_string(),

			Replacement:Lines.to_string(),

			Start,
		}],
	) {
		Ok(Each) => Each,

		Err(_) => Text.to_string(),
	}
}

struct Finder {
	Found:Option<(usize, usize)>,
}

impl<'a> Visit<'a> for Finder {
	fn visit_expression_statement(
		&mut self,

		It:&oxc_ast::ast::ExpressionStatement<'a>,
	) {
		if self.Found.is_none() {
			if let Expression::Identifier(Ident) = &It.expression {
				if Ident.name.as_str() == "__LAND_SCRIPTS__" {
					self.Found =
						Some((It.span.start as usize, It.span.end as usize));
				}
			}
		}

		walk::walk_expression_statement(self, It);
	}
}

use oxc_allocator::Allocator;
use oxc_ast::ast::{
	ArrayPatternElement,
	BindingPattern,
	CallExpression,
	Expression,
	ExpressionStatement,
	MemberExpression,
	NewExpression,
	ObjectPattern,
	VariableDeclaration,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::SourceType;

use crate::Patch;
