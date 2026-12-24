//! # Schema::Build::Method_From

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
use crate::Schema::Shape::Method::Struct as Method;
use crate::Schema::Build::Return_Text::Fn as Return_Text;
use crate::Schema::Build::Render_Signature::Fn as Render_Signature;
use crate::Schema::API;


/// Builds one structured method from its name, formal parameters, return type
/// and source text; the signature is rendered through OXC codegen.
pub(crate) fn Fn(
	Name:&str,

	Namespace:&str,

	Params:&FormalParameters<'_>,

	Return_Type:Option<&TSTypeAnnotation<'_>>,

	Text:&str,
) -> Result<Method, String> {
	let Structured = API::Params::Method_Fn::Fn(Params, Text);

	let Return = Return_Text(Return_Type, Text);

	let Signature = Render_Signature(Name, &Structured, &Return)?;

	Ok(Method {
		Name:Name.to_string(),

		Namespace:Namespace.to_string(),

		Params:Structured,

		Return,

		Signature,

		Target:Vec::new(),
	})
}
