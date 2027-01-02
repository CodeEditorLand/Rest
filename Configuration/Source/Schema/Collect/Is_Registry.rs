//! # Schema::Collect::Is_Registry: whether a type annotation is `LanguageFeatureRegistry<T>`

/// Whether a type annotation is `LanguageFeatureRegistry<T>`.
pub(crate) fn Fn(Type: &TSType<'_>) -> bool {
	let TSType::TSTypeReference(Reference) = Type else {
		return false;
	};

	if Reference.type_arguments.is_none() {
		return false;
	}

	match &Reference.type_name {
		TSTypeName::IdentifierReference(Name) => {
			Name.name.as_str() == "LanguageFeatureRegistry"
		},

		_ => false,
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
