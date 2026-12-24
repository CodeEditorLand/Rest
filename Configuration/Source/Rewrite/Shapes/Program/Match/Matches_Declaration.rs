//! # Rewrite::Shapes::Program::Match::Matches_Declaration


/// Whether a declarator's binding and initializer match the shape.
pub(crate) fn Fn(
	Find:&Find,

	Pattern:&BindingPattern<'_>,

	Init:&Expression<'_>,
) -> bool {
	match Find {
		Find::Variable_Await_Call(Name, Callee) => {
			match Binding_Name(Pattern) {
				Some(Each) if Each == *Name => {},

				_ => {
					return false;
				},
			}

			match Await_Call(Init) {
				Some(Call) => {
					match &Call.callee {
						Expression::Identifier(Ident) => {
							Ident.name.as_str() == *Callee
						},

						_ => false,
					}
				},

				None => false,
			}
		},

		Find::Variable_Await_Import(Name) => {
			match Binding_Name(Pattern) {
				Some(Each) if Each == *Name => {},

				_ => {
					return false;
				},
			}

			match Init {
				Expression::AwaitExpression(Await) => {
					match &Await.argument {
						Expression::ImportExpression(_) => true,

						_ => false,
					}
				},

				_ => false,
			}
		},

		Find::Variable_New(Name, Callee) => {
			match Binding_Name(Pattern) {
				Some(Each) if Each == *Name => {},

				_ => {
					return false;
				},
			}

			match Init {
				Expression::NewExpression(New) => {
					match &New.callee {
						Expression::Identifier(Ident) => {
							Ident.name.as_str() == *Callee
						},

						_ => false,
					}
				},

				_ => false,
			}
		},

		Find::Variable_Promise(Property) => {
			match Await_Call(Init) {
				Some(Call) => {
					(match &Call.callee {
						Expression::StaticMemberExpression(Member) => {
							match &Member.object {
								Expression::Identifier(Ident) => {
									Ident.name.as_str() == "Promise"
										&& Member.property.name.as_str()
											== "all"
								},

								_ => false,
							}
						},

						_ => false,
					}) && Pattern_Names(Pattern, Property)
				},

				None => false,
			}
		},

		_ => false,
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
use crate::Rewrite::Shapes::Program::Match::Binding_Name::Fn as Binding_Name;
use crate::Rewrite::Shapes::Program::Match::Await_Call::Fn as Await_Call;
use crate::Rewrite::Shapes::Program::Match::Pattern_Names::Fn as Pattern_Names;
