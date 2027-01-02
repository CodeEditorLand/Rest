//! # Schema::Collect::Slice: slices a source span with whitespace collapsed

/// Slices a source span with whitespace collapsed.
pub fn Fn(Text: &str, Span: Syntactic::TypeScript::Oxc::Span) -> String {
	let Start = (Span.start as usize).min(Text.len());

	let End = (Span.end as usize).min(Text.len());

	if Start >= End {
		return String::new();
	}

	Text.get(Start..End)
		.unwrap_or("")
		.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ")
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
