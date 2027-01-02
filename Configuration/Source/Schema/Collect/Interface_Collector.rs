//! # Schema::Collect::Interface_Collector: collects the `ILanguageFeaturesService` interface declaration

/// Collects the `ILanguageFeaturesService` interface declaration.
pub(crate) struct CollectInterface_Collector<'a> {
	/// Source text the AST spans index into.
	pub(crate) Text: &'a str,

	/// Collected interface declarations, in source order.
	pub(crate) Out: Vec<Interface>,

	/// First signature-rendering refusal, when one occurred.
	pub(crate) Error: Option<String>,
}

#[path = "Interface_Collector/ImplVisit.rs"]
pub mod ImplVisit;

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

use crate::Schema::Shape::Interface::ShapeInterface as Interface;
