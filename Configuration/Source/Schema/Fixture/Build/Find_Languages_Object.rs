//! # Schema::Fixture::Build::Find_Languages_Object: finds the `languages` object's property list in the parsed skeleton

/// Finds the `languages` object's property list in the parsed skeleton.
pub(crate) fn Fn<'a, 'b>(
	Program: &'b mut Program<'a>,
) -> Option<&'b mut Syntactic::TypeScript::Oxc::Vec<'a, ObjectPropertyKind<'a>>>
{
	for Statement in &mut Program.body {
		if let Statement::VariableDeclaration(Decl) = Statement {
			for Declarator in &mut Decl.declarations {
				if let BindingPattern::BindingIdentifier(ID) = &Declarator.id {
					if ID.name.as_str() == "languages" {
						if let Some(Expression::ObjectExpression(Object)) =
							&mut Declarator.init
						{
							return Some(&mut Object.properties);
						}
					}
				}
			}
		}
	}

	None
}

use std::path::Path;

use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::{
			ast::{
				BindingIdentifier,
				BindingPattern,
				Expression,
				Function,
				FunctionBody,
				FunctionType,
				IdentifierName,
				ObjectMethodKind,
				ObjectPropertyKind,
				Program,
				PropertyKey,
				Statement,
				TSInterfaceBody,
				TSInterfaceHeritage,
				TSSignature,
				TSType,
				TSTypeAnnotation,
				TSTypeName,
				TSTypeReference,
			},
			builder::AstBuilder,
		},
		Codegen::{Codegen, Context, Gen},
		SPAN,
		SourceType,
	},
	Traverse::{Visit, walk},
};

use crate::Schema::Shape::Model::ShapeModelRow as Model;
