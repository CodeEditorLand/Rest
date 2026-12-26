//! # Schema::Parse::API

/// Parse only the exported namespace functions from `vscode.d.ts`,
/// sorted by `(Namespace, Name)` with overloads in source order.
///
/// # Errors
///
/// Returns an `Err` naming the path when the file is missing or unparsable,
/// or when no `declare module 'vscode'` block exists.
pub fn Fn(VSCodeDts:&Path) -> Result<Vec<crate::Schema::API::Struct>, String> {

	let Text = Hosted::File::Read::Fn(VSCodeDts)
		.map_err(|Error| format!("{}: {}", VSCodeDts.display(), Error))?;

	crate::Schema::API::Parse::Fn(&Text, VSCodeDts)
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
