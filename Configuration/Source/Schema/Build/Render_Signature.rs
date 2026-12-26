//! # Schema::Build::Render_Signature

/// Renders `<Name>(<Params>): <Return>` through OXC codegen.
pub(crate) fn Fn(
	Name:&str,

	Params:&[Method_Param],

	Return:&str,
) -> Result<String, String> {

	let Allocator = Allocator::default();

	let Signature = Build_Method_Signature(Name, Params, Return, &Allocator)?;

	let mut Codegen = Codegen::new();

	Signature.print(&mut Codegen, Context::default().with_typescript());

	Ok(Codegen.into_source_text())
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
	Build::Build_Method_Signature::Fn as Build_Method_Signature,
	Shape::Method_Param::Struct as Method_Param,
};
