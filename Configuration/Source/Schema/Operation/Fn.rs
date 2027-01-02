//! # Schema::Operation::Fn: parses the VS Code schema and writes `<Out>/Schema.json`

/// Parses the VS Code schema and writes `<Out>/Schema.json`.
///
/// The `vscode.d.ts` path is derived from `ExtHost`'s standard location
/// (`<Editor>/src/vs/workbench/api/common/extHost.api.impl.ts` ->
/// `<Editor>/src/vscode-dts/vscode.d.ts`). Returns the number of extracted
/// language-feature declarations (interface fields + interface methods +
/// `languages` methods); API functions are stored in `Model.API`.
///
/// # Errors
///
/// Returns an `Err` when the `vscode.d.ts` path cannot be derived, a source
/// file is missing or unparsable, a required interface or object is missing or
/// duplicated, or `<Out>/Schema.json` cannot be written.
pub fn Fn(
	LanguageFeatures: &Path,

	ExtHost: &Path,

	Out: &Path,
) -> Result<usize, String> {
	let VSCodeDts = VSCode_Dts(ExtHost)?;

	Fn_With_API(LanguageFeatures, ExtHost, &VSCodeDts, Out)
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

use crate::Schema::Operation::{
	Fn_With_API::Fn as Fn_With_API,
	VSCode_Dts::Fn as VSCode_Dts,
};
