//! # Schema::Operation::Parse_ExtHost: parse the `languages` namespace object from `extHost.api.impl.ts`

/// Parse the `languages` namespace object from `extHost.api.impl.ts`.
pub(crate) fn Fn(Text: &str, Path: &Path) -> Result<Vec<Method>, String> {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Text,
		&Path.to_string_lossy(),
	);

	Check_Diagnostics(&Parsed.diagnostics, Path)?;

	let mut Collector =
		Languages_Collector { Text, Out: Vec::new(), Error: None };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Collector);

	if let Some(Error) = Collector.Error {
		return Err(format!("{}: {Error}", Path.display()));
	}

	match Collector.Out.len() {
		1 => Ok(Collector.Out.remove(0)),

		0 => {
			Err(format!(
				"languages namespace object not found in {}",
				Path.display()
			))
		},

		Count => {
			Err(format!(
				"expected one languages namespace object in {}, found {}",
				Path.display(),
				Count
			))
		},
	}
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

use crate::Schema::{
	Collect::Languages_Collector::CollectLanguages_Collector as Languages_Collector,
	Operation::Check_Diagnostics::Fn as Check_Diagnostics,
	Shape::Method::ShapeMethod as Method,
};
