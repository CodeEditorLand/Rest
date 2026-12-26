//! # Schema::Fixture::Build::Find_Languages_Object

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

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use oxc_allocator::Allocator;

use oxc_ast::{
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
};

use oxc_ast_visit::{Visit, walk};

use oxc_codegen::{Codegen, Context, Gen};

use oxc_span::{SPAN, SourceType};

use crate::Schema::Shape::Model::Struct as Model;
