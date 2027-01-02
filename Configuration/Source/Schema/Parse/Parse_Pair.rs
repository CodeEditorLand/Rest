//! # Schema::Parse::Parse_Pair: shared two-file parse for `languageFeatures.ts` and `extHost.api.impl.ts`

/// Shared two-file parse for `languageFeatures.ts` and
/// `extHost.api.impl.ts`.
pub(crate) fn Fn(
	LanguageFeatures: &Path,

	ExtHost: &Path,
) -> Result<(Vec<Interface>, Vec<Method>), String> {
	let FeaturesText =
		Hosted::File::Reads::Read::Fn(LanguageFeatures).map_err(|Error| {
			format!("{}: {}", LanguageFeatures.display(), Error)
		})?;

	let Features = Parse_Features(&FeaturesText, LanguageFeatures)?;

	let ExtHostText =
		R!((Hosted::File::Reads::Read::Fn(ExtHost)) |> Context(ExtHost.display()))?;

	Ok((vec![Features], Parse_ExtHost(&ExtHostText, ExtHost)?))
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
	Operation::{
		Parse_ExtHost::Fn as Parse_ExtHost,
		Parse_Features::Fn as Parse_Features,
	},
	Shape::{
		Interface::ShapeInterface as Interface,
		Method::ShapeMethod as Method,
	},
};
