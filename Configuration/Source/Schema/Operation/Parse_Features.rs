//! # Schema::Operation::Parse_Features

/// Parse `ILanguageFeaturesService` from `languageFeatures.ts`.
pub(crate) fn Fn(Text:&str, Path:&Path) -> Result<Interface, String> {

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,

		Text,

		&Path.to_string_lossy(),
	);

	Check_Diagnostics(&Parsed.diagnostics, Path)?;

	let mut Collector =
		Interface_Collector { Text, Out:Vec::new(), Error:None };

	Collector.visit_program(&Parsed.program);

	if let Some(Error) = Collector.Error {
		return Err(format!("{}: {Error}", Path.display()));
	}

	match Collector.Out.len() {
		1 => Ok(Collector.Out.remove(0)),

		0 => {
			Err(format!(
				"interface ILanguageFeaturesService not found in {}",

				Path.display()
			))
		},

		Count => {
			Err(format!(
				"expected one interface ILanguageFeaturesService in {}, found \
				 {}",
				Path.display(),

				Count
			))
		},
	}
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
	Collect::Interface_Collector::Struct as Interface_Collector,
	Operation::Check_Diagnostics::Fn as Check_Diagnostics,
	Shape::Interface::Struct as Interface,
};
