//! Parses the VS Code sources into the typed schema model.

#[path = "Parse/Fn_With_API.rs"]
pub mod Fn_With_API;

/// Exported `vscode.d.ts` API function parsing.
#[path = "Parse/API.rs"]
pub mod API;

/// `vscode.d.ts` declaration inventory parsing.
#[path = "Parse/Types.rs"]
pub mod Types;

#[path = "Parse/Parse_Pair.rs"]
pub mod Parse_Pair;

/// Parse `LanguageFeatures` and `ExtHost` into a `Model` without API
/// methods (`API` is empty).
///
/// # Errors
///
/// Returns an `Err` naming the path when a file is missing or unparsable,
/// or when the interface or `languages` object is missing or duplicated.
pub fn Fn(LanguageFeatures:&Path, ExtHost:&Path) -> Result<Model, String> {

	Parse_Pair(LanguageFeatures, ExtHost).map(|(Interfaces, Methods)| {
		Model {
			Interfaces,
			Methods,
			API:Vec::new(),
			Types:crate::Schema::Types::Struct::default(),
		}
	})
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

use crate::Schema::{
	Parse::{API::Fn as API, Parse_Pair::Fn as Parse_Pair, Types::Fn as Types},
	Shape::Model::Struct as Model,
};
