//! # Schema::Collect::Interface_Collector::ImplVisit: Visit for Struct


impl<'a> Visit<'a> for Struct<'a> {
	fn visit_ts_interface_declaration(
		&mut self,

		It:&TSInterfaceDeclaration<'a>,
	) {
		if It.id.name.as_str() != "ILanguageFeaturesService" {
			return;
		}

		let Name = It.id.name.to_string();

		let mut Fields:Vec<Field> = Vec::new();

		let mut Methods:Vec<Method> = Vec::new();

		for Member in &It.body.body {
			match Member {
				TSSignature::TSPropertySignature(Property) => {
					Property_Field(Property, self.Text, &mut Fields);
				},

				TSSignature::TSMethodSignature(Method) => {
					match Method_Signature(Method, self.Text, &Name) {
						Ok(Some(Each)) => Methods.push(Each),

						Ok(None) => {},

						Err(Error) => {
							self.Error = Some(Error);

							return;
						},
					}
				},

				_ => {},
			}
		}

		self.Out.push(Interface { Name, Fields, Methods });
	}
}

use std::path::Path;
use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use oxc_allocator::Allocator;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::BindingRestElement;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Expression;
use oxc_ast::ast::FormalParameter;
use oxc_ast::ast::FormalParameterKind;
use oxc_ast::ast::FormalParameterRest;
use oxc_ast::ast::FormalParameters;
use oxc_ast::ast::ObjectExpression;
use oxc_ast::ast::ObjectPropertyKind;
use oxc_ast::ast::PropertyKey;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSInterfaceDeclaration;
use oxc_ast::ast::TSMethodSignature;
use oxc_ast::ast::TSMethodSignatureKind;
use oxc_ast::ast::TSModuleBlock;
use oxc_ast::ast::TSNamespaceDeclaration;
use oxc_ast::ast::TSNamespaceDeclarationBody;
use oxc_ast::ast::TSPropertySignature;
use oxc_ast::ast::TSSignature;
use oxc_ast::ast::TSType;
use oxc_ast::ast::TSTypeAnnotation;
use oxc_ast::ast::TSTypeName;
use oxc_ast::ast::VariableDeclarator;
use oxc_ast::builder::AstBuilder;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_codegen::Codegen;
use oxc_codegen::Context;
use oxc_codegen::Gen;
use oxc_span::GetSpan;
use oxc_span::SPAN;
use oxc_span::SourceType;
use serde::Deserialize;
use serde::Serialize;
use crate::Schema::Shape::Interface::Struct as Interface;
use crate::Schema::Shape::Field::Struct as Field;
use crate::Schema::Shape::Method::Struct as Method;
use crate::Schema::Build::Property_Field::Fn as Property_Field;
use crate::Schema::Build::Method_Signature::Fn as Method_Signature;
use super::Struct;
