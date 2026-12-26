//! # Schema::Fixture::Feature::Ext_Host

/// Builds the `extHost.api.impl.ts` fixture text from `Model.Methods`.
pub fn Fn(Model:&Model) -> Result<String, String> {

	Ok(Ext_Host_With_Prelude(Model)?.0)
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use oxc_allocator::Allocator;

use oxc_ast::{
	ast::{
		BindingIdentifier,
		BindingPattern,
		Expression,
		Function,
		FunctionBody,
		FunctionType,
		IdentifierName,
		ObjectMethodKind,
		ObjectPropertyKind,
		Program,
		PropertyKey,
		Statement,
		TSInterfaceBody,
		TSInterfaceHeritage,
		TSSignature,
		TSType,
		TSTypeAnnotation,
		TSTypeName,
		TSTypeReference,
	},
	builder::AstBuilder,
};

use oxc_ast_visit::{Visit, walk};

use oxc_codegen::{Codegen, Context, Gen};

use oxc_span::{SPAN, SourceType};

use crate::Schema::{
	Fixture::Feature::Ext_Host_With_Prelude::Fn as Ext_Host_With_Prelude,
	Shape::Model::Struct as Model,
};
