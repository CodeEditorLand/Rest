//! # Schema::Fixture::Build::Find_Languages_Object

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::BindingIdentifier;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::Expression;
use oxc_ast::ast::Function;
use oxc_ast::ast::FunctionBody;
use oxc_ast::ast::FunctionType;
use oxc_ast::ast::IdentifierName;
use oxc_ast::ast::ObjectMethodKind;
use oxc_ast::ast::ObjectPropertyKind;
use oxc_ast::ast::Program;
use oxc_ast::ast::PropertyKey;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSInterfaceBody;
use oxc_ast::ast::TSInterfaceHeritage;
use oxc_ast::ast::TSSignature;
use oxc_ast::ast::TSType;
use oxc_ast::ast::TSTypeAnnotation;
use oxc_ast::ast::TSTypeName;
use oxc_ast::ast::TSTypeReference;
use oxc_ast::builder::AstBuilder;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_codegen::Codegen;
use oxc_codegen::Context;
use oxc_codegen::Gen;
use oxc_span::SPAN;
use oxc_span::SourceType;

use crate::Schema::Shape::Model::Struct as Model;


/// Finds the `languages` object's property list in the parsed skeleton.
pub(crate) fn Fn<'a, 'b>(
	Program:&'b mut Program<'a>,
) -> Option<&'b mut oxc_allocator::Vec<'a, ObjectPropertyKind<'a>>> {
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
