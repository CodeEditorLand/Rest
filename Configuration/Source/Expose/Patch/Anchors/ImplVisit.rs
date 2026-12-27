//! # Expose::Patch::Anchors::ImplVisit: find the import, startup and complete anchors

impl<'a> Visit<'a> for Anchors {
	fn visit_import_declaration(&mut self, It:&ImportDeclaration<'a>) {
		let Source = R!(It.source.value.as_str() |> Default);

		let Anchor = match self.Desktop {
			true => Source.ends_with("/nls.js") || Source == "../../nls.js",

			false => Source.ends_with("performance.js"),
		};

		if Anchor && self.Import.is_none() {
			self.Import = Some(It.span.end as usize);
		}

		walk::walk_import_declaration(self, It);
	}

	fn visit_variable_declaration(&mut self, It:&VariableDeclaration<'a>) {
		if self.Startup.is_none() {
			let Matches = It.declarations.iter().any(|Each| {
				Each.id
					.get_identifier_name()
					.map(|Each| Each.as_str() == "instantiationService")
					.unwrap_or(false)
					&& (match &Each.init {
						Some(Expression::CallExpression(Each)) => {
							Property(&Each.callee).as_deref() == Some("startup")
						},

						_ => false,
					})
			});

			if Matches {
				self.Startup = Some(It.span.end as usize);
			}
		}

		walk::walk_variable_declaration(self, It);
	}

	fn visit_expression_statement(
		&mut self,

		It:&Syntactic::TypeScript::Oxc::Ast::ast::ExpressionStatement<'a>,
	) {
		if self.Ready.is_none() {
			match &It.expression {
				Expression::CallExpression(Each) => {


					if (Property(&Each.callee).as_deref() == Some("complete")) && Each.arguments.iter().any(|Each| {
						matches!(Each, Argument::Identifier(Each) if Each.name.as_str() == "workbench")
					}) {
						self.Ready = Some(It.span.end as usize);
					}
				},

				_ => {},
			}
		}

		walk::walk_expression_statement(self, It);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Argument,
	Expression,
	ImportDeclaration,
	VariableDeclaration,
};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::GetSpan;

use super::{super::Property::Fn as Property, Struct as Anchors};
