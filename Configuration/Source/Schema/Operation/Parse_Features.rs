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

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Collector);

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
use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{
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
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::Codegen::{Codegen, Context, Gen};
use Syntactic::TypeScript::Oxc::{GetSpan, SPAN, SourceType};
use serde::{Deserialize, Serialize};

use crate::Schema::{
	Collect::Interface_Collector::Struct as Interface_Collector,
	Operation::Check_Diagnostics::Fn as Check_Diagnostics,
	Shape::Interface::Struct as Interface,
};
