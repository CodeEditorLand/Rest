//! # Schema::Fixture::Build::Type_References::ImplVisit: Visit for Struct


impl<'a> Visit<'a> for Struct {
	fn visit_ts_type_reference(&mut self, It:&TSTypeReference<'a>) {
		match &It.type_name {
			TSTypeName::IdentifierReference(Name) => {
				self.Bare.insert(Name.name.to_string());
			},

			TSTypeName::QualifiedName(Qualified) => {
				if let TSTypeName::IdentifierReference(Left) = &Qualified.left {
					self.Qualified
						.entry(Left.name.to_string())
						.or_default()
						.insert(Qualified.right.name.to_string());
				}
			},

			_ => {},
		}

		walk::walk_ts_type_reference(self, It);
	}
}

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
use super::Struct;
