//! # Schema::Shape::Method


/// One method, either on an interface or on the `languages` namespace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Exact method name (`registerCodeActionsProvider`, ...).
	pub Name:String,

	/// Namespace the method belongs to (`languages` or the interface name).
	pub Namespace:String,

	/// Structured parameters in source order, including a trailing rest
	/// parameter.
	#[serde(default)]
	pub Params:Vec<Method_Param>,

	/// Exact return type text (`void`, `vscode.Disposable`), empty when the
	/// source has no return annotation.
	#[serde(default)]
	pub Return:String,

	/// Signature with parameters and return type, rendered through OXC codegen
	/// from `Params` and `Return`.
	pub Signature:String,

	/// `extHostLanguageFeatures.register*Provider` calls made by this method.
	#[serde(
		default,
		skip_serializing_if = "Vec::is_empty",
		rename = "targets"
	)]
	pub Target:Vec<String>,
}

use std::path::Path;
use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use oxc_allocator::Allocator;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::BindingRestElement;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Expression;
use oxc_ast::ast::FormalParameter;
use oxc_ast::ast::FormalParameterKind;
use oxc_ast::ast::FormalParameterRest;
use oxc_ast::ast::FormalParameters;
use oxc_ast::ast::ObjectExpression;
use oxc_ast::ast::ObjectPropertyKind;
use oxc_ast::ast::PropertyKey;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSInterfaceDeclaration;
use oxc_ast::ast::TSMethodSignature;
use oxc_ast::ast::TSMethodSignatureKind;
use oxc_ast::ast::TSModuleBlock;
use oxc_ast::ast::TSNamespaceDeclaration;
use oxc_ast::ast::TSNamespaceDeclarationBody;
use oxc_ast::ast::TSPropertySignature;
use oxc_ast::ast::TSSignature;
use oxc_ast::ast::TSType;
use oxc_ast::ast::TSTypeAnnotation;
use oxc_ast::ast::TSTypeName;
use oxc_ast::ast::VariableDeclarator;
use oxc_ast::builder::AstBuilder;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_codegen::Codegen;
use oxc_codegen::Context;
use oxc_codegen::Gen;
use oxc_span::GetSpan;
use oxc_span::SPAN;
use oxc_span::SourceType;
use serde::Deserialize;
use serde::Serialize;
use crate::Schema::Shape::Method_Param::Struct as Method_Param;
