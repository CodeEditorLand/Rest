//! # Schema::Operation::Check_Diagnostics: refuse a parse with diagnostics, naming the file and every diagnostic

/// Refuse a parse with diagnostics, naming the file and every diagnostic.
pub(crate) fn Fn<T: std::fmt::Display>(
	Diagnostics: &[T],

	Path: &Path,
) -> Result<(), String> {
	if Diagnostics.is_empty() {
		return Ok(());
	}

	let Errors: Vec<String> = R!(Texted_List(Diagnostics));

	Err(format!("{}: parse errors: {}", Path.display(), Errors.join("; ")))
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
