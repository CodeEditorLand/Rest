//! # Rewrite::Shapes::Program::Render::Fill_Scripts: substitute the script lines for the bootstrap's `__LAND_SCRIPTS__` placeholder

/// Substitute the script lines for the bootstrap's `__LAND_SCRIPTS__`
/// placeholder.
///
/// The placeholder is a standalone expression statement in the compiled
/// bootstrap; its AST span is replaced with the rendered script lines through
/// the shared parse-once `Syntactic::TypeScript::Rewrite::Fn::Fn` pass and
/// `Syntactic::TypeScript::Rewrite::Edits`. The surrounding template text is
/// preserved byte for byte.
pub(crate) fn Fn(Program: &str, Lines: &str) -> String {
	let Text = Program.trim_end();

	Syntactic::TypeScript::Rewrite::Fn::Fn(
		Text,
		"bootstrap.cts",
		|Program, Edits| {
			let mut Finder = Finder { Found: None };

			Syntactic::TypeScript::Traverse::Fn(Program, &mut Finder);

			match Finder.Found {
				Some(Span) => Edits.Replace(Span, Lines.to_string()),

				None => Ok(()),
			}
		},
	)
	.unwrap_or_else(|_| Text.to_string())
}

struct Finder {
	Found: Option<Syntactic::TypeScript::Oxc::Span>,
}

impl<'a> Syntactic::TypeScript::Traverse::Visit<'a> for Finder {
	fn visit_expression_statement(
		&mut self,

		It: &Syntactic::TypeScript::Oxc::Ast::ast::ExpressionStatement<'a>,
	) {
		if self.Found.is_none() {
			if let Syntactic::TypeScript::Oxc::Ast::ast::Expression::Identifier(Ident) = &It.expression
			{
				if Ident.name.as_str() == "__LAND_SCRIPTS__" {
					self.Found = Some(It.span);
				}
			}
		}

		Syntactic::TypeScript::Traverse::walk::walk_expression_statement(
			self, It,
		);
	}
}
