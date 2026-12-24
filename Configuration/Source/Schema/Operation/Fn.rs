//! # Schema::Operation::Fn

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
use crate::Schema::Operation::Fn_With_API::Fn as Fn_With_API;
use crate::Schema::Operation::VSCode_Dts::Fn as VSCode_Dts;


/// Parses the VS Code schema and writes `<Out>/Schema.json`.
///
/// The `vscode.d.ts` path is derived from `ExtHost`'s standard location
/// (`<Editor>/src/vs/workbench/api/common/extHost.api.impl.ts` ->
/// `<Editor>/src/vscode-dts/vscode.d.ts`). Returns the number of extracted
/// language-feature declarations (interface fields + interface methods +
/// `languages` methods); API functions are stored in `Model.API`.
///
/// # Errors
///
/// Returns an `Err` when the `vscode.d.ts` path cannot be derived, a source
/// file is missing or unparsable, a required interface or object is missing or
/// duplicated, or `<Out>/Schema.json` cannot be written.
pub fn Fn(
	LanguageFeatures:&Path,

	ExtHost:&Path,

	Out:&Path,
) -> Result<usize, String> {
	let VSCodeDts = VSCode_Dts(ExtHost)?;

	Fn_With_API(LanguageFeatures, ExtHost, &VSCodeDts, Out)
}
