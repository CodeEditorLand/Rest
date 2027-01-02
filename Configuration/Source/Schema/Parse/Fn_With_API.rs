//! # Schema::Parse::Fn_With_API: parse `LanguageFeatures`, `ExtHost` and `VSCodeDts` into a `Model`

/// Parse `LanguageFeatures`, `ExtHost` and `VSCodeDts` into a `Model`.
///
/// # Errors
///
/// Returns an `Err` under the same conditions as `Fn`, plus a missing,
/// unparsable or module-less `VSCodeDts`.
pub fn Fn(
	LanguageFeatures: &Path,

	ExtHost: &Path,

	VSCodeDts: &Path,
) -> Result<Model, String> {
	let (Interfaces, Methods) = Parse_Pair(LanguageFeatures, ExtHost)?;

	let API = API(VSCodeDts)?;

	Ok(Model { Interfaces, Methods, API, Types: Types(VSCodeDts)? })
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
	Parse::{API::Fn as API, Parse_Pair::Fn as Parse_Pair, Types::Fn as Types},
	Shape::Model::ShapeModelRow as Model,
};
