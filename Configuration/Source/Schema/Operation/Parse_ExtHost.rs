//! # Schema::Operation::Parse_ExtHost

/// Parse the `languages` namespace object from `extHost.api.impl.ts`.
pub(crate) fn Fn(Text:&str, Path:&Path) -> Result<Vec<Method>, String> {

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,

		Text,

		&Path.to_string_lossy(),
	);

	Check_Diagnostics(&Parsed.diagnostics, Path)?;

	let mut Collector =
		Languages_Collector { Text, Out:Vec::new(), Error:None };

	Collector.visit_program(&Parsed.program);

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
	Collect::Languages_Collector::Struct as Languages_Collector,
	Operation::Check_Diagnostics::Fn as Check_Diagnostics,
	Shape::Method::Struct as Method,
};
