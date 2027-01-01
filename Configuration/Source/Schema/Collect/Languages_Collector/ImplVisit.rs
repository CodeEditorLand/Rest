//! # Schema::Collect::Languages_Collector::ImplVisit: Visit for Struct

impl<'a> Visit<'a> for CollectLanguages_Collector<'a> {

	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		let BindingPattern::BindingIdentifier(ID) = &It.id else {
			walk::walk_variable_declarator(self, It);

			return;
		};

		if ID.name.as_str() != "languages" {
			walk::walk_variable_declarator(self, It);

			return;
		}

		let Some(Expression::ObjectExpression(Object)) = &It.init else {
			walk::walk_variable_declarator(self, It);

			return;
		};

		match Languages_Methods(Object, self.Text) {
			Ok(Methods) => self.Out.push(Methods),

			Err(Error) => self.Error = Some(Error),
		}
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::{
			ast::{
				BindingPattern,
				BindingRestElement,
				CallExpression,
				Declaration,
				Expression,
				FormalParameter,
				FormalParameterKind,
				FormalParameterRest,
				FormalParameters,
				ObjectExpression,
				ObjectPropertyKind,
				PropertyKey,
				Statement,
				TSInterfaceDeclaration,
				TSMethodSignature,
				TSMethodSignatureKind,
				TSModuleBlock,
				TSNamespaceDeclaration,
				TSNamespaceDeclarationBody,
				TSPropertySignature,
				TSSignature,
				TSType,
				TSTypeAnnotation,
				TSTypeName,
				VariableDeclarator,
			},
			builder::AstBuilder,
		},
		Codegen::{Codegen, Context, Gen},
		GetSpan,
		SPAN,
		SourceType,
	},
	Traverse::{Visit, walk},
};

use serde::{Deserialize, Serialize};

use crate::Schema::Collect::Languages_Methods::Fn as Languages_Methods;

use super::CollectLanguages_Collector;
