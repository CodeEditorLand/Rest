//! # Schema::Operation::Fn_With_API


/// Parses the VS Code schema with an explicit `vscode.d.ts` path and writes
/// `<Out>/Schema.json`.
///
/// Returns the number of extracted language-feature declarations (interface
/// fields + interface methods + `languages` methods); API functions are stored
/// in `Model.API`.
///
/// # Errors
///
/// Returns an `Err` when a source file is missing or unparsable, a required
/// interface or object is missing or duplicated, or `<Out>/Schema.json` cannot
/// be written.
pub fn Fn(
	LanguageFeatures:&Path,

	ExtHost:&Path,

	VSCodeDts:&Path,

	Out:&Path,
) -> Result<usize, String> {
	let Model = Parse::Fn_With_API::Fn(LanguageFeatures, ExtHost, VSCodeDts)?;

	Fn_With_Model(&Model, Out)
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
use crate::Schema::Shape::Model::Struct as Model;
use crate::Schema::Operation::Fn_With_Model::Fn as Fn_With_Model;
use crate::Schema::Parse;
