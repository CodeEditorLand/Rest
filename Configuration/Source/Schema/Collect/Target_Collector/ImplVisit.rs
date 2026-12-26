//! # Schema::Collect::Target_Collector::ImplVisit: Visit for Struct

impl<'a> Visit<'a> for Struct {

	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Expression::StaticMemberExpression(Member) = &It.callee {
			if let Expression::Identifier(Object) = &Member.object {
				let Name = Member.property.name.as_str();

				if Object.name.as_str() == "extHostLanguageFeatures"
					&& Is_Register_Provider(Name)

					&& !self.Target.iter().any(|Each| Each == Name)

				{
					self.Target.push(Name.to_string());
				}
			}
		}

		walk::walk_call_expression(self, It);
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use oxc_allocator::Allocator;

use oxc_ast::{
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
};

use oxc_ast_visit::{Visit, walk};

use oxc_codegen::{Codegen, Context, Gen};

use oxc_span::{GetSpan, SPAN, SourceType};

use serde::{Deserialize, Serialize};

use crate::Schema::Collect::Is_Register_Provider::Fn as Is_Register_Provider;

use super::Struct;
