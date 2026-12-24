//! # Schema::Operation::Fn_With_Model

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


/// Writes `<Out>/Schema.json` from an already parsed model and returns the
/// extracted language-feature declaration count.
///
/// # Errors
///
/// Returns an `Err` when `<Out>/Schema.json` cannot be written.
pub fn Fn(Model:&Model, Out:&Path) -> Result<usize, String> {
	Hosted::File::Ensure::Fn(Out)?;

	Hosted::JSON::Write::Fn(&Out.join("Schema.json"), Model)?;

	Ok(Model
		.Interfaces
		.iter()
		.map(|Each| Each.Fields.len() + Each.Methods.len())
		.sum::<usize>()
		+ Model.Methods.len())
}
