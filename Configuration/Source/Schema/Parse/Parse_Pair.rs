//! # Schema::Parse::Parse_Pair

/// Shared two-file parse for `languageFeatures.ts` and
/// `extHost.api.impl.ts`.
pub(crate) fn Fn(
	LanguageFeatures:&Path,

	ExtHost:&Path,
) -> Result<(Vec<Interface>, Vec<Method>), String> {

	let FeaturesText =
		Hosted::File::Read::Fn(LanguageFeatures).map_err(|Error| {
			format!("{}: {}", LanguageFeatures.display(), Error)
		})?;

	let Features = Parse_Features(&FeaturesText, LanguageFeatures)?;

	let ExtHostText = Hosted::File::Read::Fn(ExtHost)
		.map_err(|Error| format!("{}: {}", ExtHost.display(), Error))?;

	Ok((vec![Features], Parse_ExtHost(&ExtHostText, ExtHost)?))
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
	Operation::{
		Parse_ExtHost::Fn as Parse_ExtHost,
		Parse_Features::Fn as Parse_Features,
	},
	Shape::{Interface::Struct as Interface, Method::Struct as Method},
};
