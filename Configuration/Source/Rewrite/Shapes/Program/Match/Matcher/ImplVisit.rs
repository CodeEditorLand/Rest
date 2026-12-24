//! # Rewrite::Shapes::Program::Match::Matcher::ImplVisit: Visit for Struct


impl<'a> Visit<'a> for Struct {
	fn visit_expression_statement(&mut self, It:&ExpressionStatement<'a>) {
		if let Expression::CallExpression(Call) = &It.expression {
			match self.Find {
				Find::Call_Statement(Callee) => {
					if let Expression::Identifier(Ident) = &Call.callee {
						if Ident.name.as_str() == Callee {
							self.Hits.push((
								It.span.start as usize,
								It.span.end as usize,
							));
						}
					}
				},

				Find::Member_Call_Statement(Object, Property) => {
					match &Call.callee {
						Expression::StaticMemberExpression(Member) => {
							match &Member.object {
								Expression::Identifier(Ident) => {
									if Ident.name.as_str() == Object
										&& Member.property.name.as_str()
											== Property
									{
										self.Hits.push((
											It.span.start as usize,
											It.span.end as usize,
										));
									}
								},

								_ => {},
							}
						},

						_ => {},
					}
				},

				_ => {},
			}
		}

		walk::walk_expression_statement(self, It);
	}

	fn visit_variable_declaration(&mut self, It:&VariableDeclaration<'a>) {
		if It.declarations.len() == 1 {
			let Declarator = &It.declarations[0];

			if let Some(Init) = &Declarator.init {
				if Matches_Declaration(&self.Find, &Declarator.id, Init) {
					self.Hits
						.push((It.span.start as usize, It.span.end as usize));
				}
			}
		}

		walk::walk_variable_declaration(self, It);
	}

	fn visit_new_expression(&mut self, It:&NewExpression<'a>) {
		if let Find::New_Expression(Callee) = self.Find {
			if let Expression::Identifier(Ident) = &It.callee {
				if Ident.name.as_str() == Callee {
					self.Hits
						.push((It.span.start as usize, It.span.end as usize));
				}
			}
		}

		walk::walk_new_expression(self, It);
	}

	fn visit_method_definition(
		&mut self,

		It:&oxc_ast::ast::MethodDefinition<'a>,
	) {
		if let Find::Method(Name) = self.Find {
			match &It.key {
				oxc_ast::ast::PropertyKey::StaticIdentifier(Ident) => {
					if Ident.name.as_str() == Name {
						if let Some(Body) = &It.value.body {
							let Start = Body.span.start as usize + 1;

							self.Hits.push((Start, Start));
						}
					}
				},

				_ => {},
			}
		}

		walk::walk_method_definition(self, It);
	}
}

use oxc_allocator::Allocator;
use oxc_ast::ast::ArrayPatternElement;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Expression;
use oxc_ast::ast::ExpressionStatement;
use oxc_ast::ast::MemberExpression;
use oxc_ast::ast::NewExpression;
use oxc_ast::ast::ObjectPattern;
use oxc_ast::ast::VariableDeclaration;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_span::SourceType;

use crate::Patch;
use crate::Rewrite::Shapes::Program::Contract::Find::Enum as Find;
use crate::Rewrite::Shapes::Program::Match::Matches_Declaration::Fn as Matches_Declaration;
use super::Struct;
