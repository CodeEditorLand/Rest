//! # Schema::Parse::API: parse only the exported namespace functions from `vscode.d.ts`, sorted by `(Namespace, Name)` with overloads in source order

/// Parse only the exported namespace functions from `vscode.d.ts`,
/// sorted by `(Namespace, Name)` with overloads in source order.
///
/// # Errors
///
/// Returns an `Err` naming the path when the file is missing or unparsable,
/// or when no `declare module 'vscode'` block exists.
pub fn Fn(
	VSCodeDts: &Path,
) -> Result<Vec<crate::Schema::API::SchemaAPI>, String> {
	let Text = R!((Hosted::File::Reads::Read::Fn(VSCodeDts)) |> Context(VSCodeDts.display()))?;

	crate::Schema::API::Parse::Fn(&Text, VSCodeDts)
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
