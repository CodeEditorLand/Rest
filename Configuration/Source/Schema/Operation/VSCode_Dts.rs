//! # Schema::Operation::VSCode_Dts

/// Derives the vendored `vscode.d.ts` path from an `extHost.api.impl.ts` path.
pub(crate) fn Fn(ExtHost:&Path) -> Result<PathBuf, String> {

	let Source = ExtHost.ancestors().nth(5).ok_or_else(|| {
		format!("cannot derive vscode.d.ts from {}", ExtHost.display())
	})?;

	Ok(Source.join("vscode-dts").join("vscode.d.ts"))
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
