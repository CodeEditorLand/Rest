//! # Schema::Operation::Fn_With_Model: writes `<Out>/Schema.json` from an already parsed model and returns the extracted language-feature declaration count

/// Writes `<Out>/Schema.json` from an already parsed model and returns the
/// extracted language-feature declaration count.
///
/// # Errors
///
/// Returns an `Err` when `<Out>/Schema.json` cannot be written.
pub fn Fn(Model: &Model, Out: &Path) -> Result<usize, String> {
	Hosted::File::Writes::Ensure::Fn(Out)?;

	Hosted::JSON::Write::Fn(&Out.join("Schema.json"), Model)?;

	Ok(Model
		.Interfaces
		.iter()
		.map(|Each| Each.Fields.len() + Each.Methods.len())
		.sum::<usize>()
		+ Model.Methods.len())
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

use crate::Schema::Shape::Model::ShapeModelRow as Model;
