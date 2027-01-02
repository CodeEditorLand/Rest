//! # Schema::Parse::Types: parse the declaration inventory from `vscode.d.ts`

/// Parse the declaration inventory from `vscode.d.ts`.
///
/// # Errors
///
/// Returns an `Err` naming the path when the file is missing or unparsable,
/// or when no `declare module 'vscode'` block exists.
pub fn Fn(
	VSCodeDts: &Path,
) -> Result<crate::Schema::Types::SchemaTypes, String> {
	let Text = R!((Hosted::File::Reads::Read::Fn(VSCodeDts)) |> Context(VSCodeDts.display()))?;

	crate::Schema::Types::Parse::Fn(&Text, VSCodeDts)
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
