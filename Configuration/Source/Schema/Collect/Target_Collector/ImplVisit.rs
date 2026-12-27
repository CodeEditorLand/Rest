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
use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{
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
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::Codegen::{Codegen, Context, Gen};
use Syntactic::TypeScript::Oxc::{GetSpan, SPAN, SourceType};
use serde::{Deserialize, Serialize};

use crate::Schema::Collect::Is_Register_Provider::Fn as Is_Register_Provider;
use super::Struct;
