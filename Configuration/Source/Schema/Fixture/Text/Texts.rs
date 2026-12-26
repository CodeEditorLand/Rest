//! # Schema::Fixture::Text::Texts

/// Returns `(file name, text)` pairs for both generated fixtures without
/// writing them.
///
/// # Errors
///
/// Returns an `Err` under the same model conditions as `Fn`, except the parse
/// check, tsrs Gate and file writes.
pub fn Fn(Model:&Model) -> Result<Vec<(&'static str, String)>, String> {

	Ok(vec![
		("languageFeatures.ts", Language_Features(Model)?),

		("extHost.api.impl.ts", Ext_Host(Model)?),
	])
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
	Fixture::Feature::{
		Ext_Host::Fn as Ext_Host,
		Language_Features::Fn as Language_Features,
	},
	Shape::Model::Struct as Model,
};
