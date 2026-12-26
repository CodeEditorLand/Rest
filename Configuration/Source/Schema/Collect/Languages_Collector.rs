//! # Schema::Collect::Languages_Collector

/// Collects the `languages` namespace object and its `register*Provider`
/// methods.
pub(crate) struct Struct<'a> {

	/// Source text the AST spans index into.
	pub(crate) Text:&'a str,

	/// Collected method lists, one per `languages` object found.
	pub(crate) Out:Vec<Vec<Method>>,

	/// First signature-rendering refusal, when one occurred.
	pub(crate) Error:Option<String>,
}

#[path = "Languages_Collector/ImplVisit.rs"]
pub mod ImplVisit;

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

use crate::Schema::Shape::Method::Struct as Method;
