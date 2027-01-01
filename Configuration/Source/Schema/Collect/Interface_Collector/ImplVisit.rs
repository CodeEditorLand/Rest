//! # Schema::Collect::Interface_Collector::ImplVisit: Visit for Struct

impl<'a> Visit<'a> for CollectInterface_Collector<'a> {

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

use crate::Schema::{
	Build::{
		Method_Signature::Fn as Method_Signature,
		Property_Field::Fn as Property_Field,
	},
	Shape::{
		Field::ShapeField as Field,
		Interface::ShapeInterface as Interface,
		Method::ShapeMethod as Method,
	},
};

use super::CollectInterface_Collector;
