//! # Rewrite::Ast::Method_Span: the span of a named class method

/// The byte span of the first class method with the given name.
pub(crate) fn Fn(
	Program:&oxc_ast::ast::Program<'_>,

	Name:&str,
) -> Option<(usize, usize)> {
	let mut Finder = Finder { Name, Found:None };

	Finder.visit_program(Program);

	Finder.Found
}

struct Finder<'a> {
	Name:&'a str,

	Found:Option<(usize, usize)>,
}

impl<'a> Visit<'a> for Finder<'_> {
	fn visit_method_definition(
		&mut self,
		It:&oxc_ast::ast::MethodDefinition<'a>,
	) {
		if self.Found.is_none() {
			if let oxc_ast::ast::PropertyKey::StaticIdentifier(Ident) = &It.key {
				if Ident.name.as_str() == self.Name && It.value.body.is_some()
				{
					let Span = It.span;

					self.Found =
						Some((Span.start as usize, Span.end as usize));
				}
			}
		}

		walk::walk_method_definition(self, It);
	}
}

use oxc_ast::ast::MethodDefinition;
use oxc_ast_visit::{Visit, walk};
use oxc_span::GetSpan;
