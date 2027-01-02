//! # Schema::Operation::API_Params: maps `"<Namespace>.<Name>"` to its parameter list for every API method

/// Maps `"<Namespace>.<Name>"` to its parameter list for every API method.
///
/// Overloaded functions keep the first source-order overload here; every
/// overload remains in `Model.API`.
pub fn Fn(Model: &Model) -> BBTreeMap<String, Vec<API_Param>> {
	let mut Map: BBTreeMap<String, Vec<API_Param>> = BBTreeMap::new();

	for API in &Model.API {
		Map.entry(format!("{}.{}", API.Namespace, API.Name))
			.or_insert_with(|| API.Params.clone());
	}

	Map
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

use crate::Schema::Shape::{
	API_Param::ShapeAPI_Param as API_Param,
	Model::ShapeModelRow as Model,
};
