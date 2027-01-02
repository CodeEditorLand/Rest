//! # Schema::Shape::Method: one method, either on an interface or on the `languages` namespace

/// One method, either on an interface or on the `languages` namespace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapeMethod {
	/// Exact method name (`registerCodeActionsProvider`, ...).
	pub Name: String,

	/// Namespace the method belongs to (`languages` or the interface name).
	pub Namespace: String,

	/// Structured parameters in source order, including a trailing rest
	/// parameter.
	#[serde(default)]
	pub Params: Vec<Method_Param>,

	/// Exact return type text (`void`, `vscode.Disposable`), empty when the
	/// source has no return annotation.
	#[serde(default)]
	pub Return: String,

	/// Signature with parameters and return type, rendered through OXC codegen
	/// from `Params` and `Return`.
	pub Signature: String,

	/// `extHostLanguageFeatures.register*Provider` calls made by this method.
	#[serde(
		default,
		skip_serializing_if = "Vec::is_empty",
		rename = "targets"
	)]
	pub Target: Vec<String>,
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

use crate::Schema::Shape::Method_Param::ShapeMethod_Param as Method_Param;
