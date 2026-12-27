//! # Rewrite::Ast::Method_Span: the span of a named class method

/// The byte span of the first class method with the given name.
pub(crate) fn Fn(
	Program:&Syntactic::TypeScript::Oxc::Ast::ast::Program<'_>,

	Name:&str,
) -> Option<(usize, usize)> {
	let mut Finder = Finder { Name, Found:None };

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Finder);

	Finder.Found
}

struct Finder<'a> {
	Name:&'a str,

	Found:Option<(usize, usize)>,
}

impl<'a, 'b> Visit<'a> for Finder<'b> {
	fn visit_method_definition(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::MethodDefinition<'a>,
	) {
		if self.Found.is_none() {
			if let Syntactic::TypeScript::Oxc::Ast::ast::PropertyKey::StaticIdentifier(Ident) = &It.key
			{
				if Ident.name.as_str() == self.Name && It.value.body.is_some() {
					let Span = It.span;

					self.Found = Some((Span.start as usize, Span.end as usize));
				}
			}
		}

		walk::walk_method_definition(self, It);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::MethodDefinition;
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::GetSpan;
