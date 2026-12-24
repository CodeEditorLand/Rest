//! # Schema::Build::Build_Method_Signature


/// Builds one OXC method signature from the structured name, parameters and
/// return type.
pub(crate) fn Fn<'a>(
	Name:&str,

	Params:&[Method_Param],

	Return:&str,

	Allocator:&'a Allocator,
) -> Result<TSSignature<'a>, String> {
	let Builder = AstBuilder::new(Allocator);

	let Key = PropertyKey::new_static_identifier(
		SPAN,
		Allocator.alloc_str(Name),
		&Builder,
	);

	let Parameters = Build_Params(Params, Allocator)?;

	let Return_Type = match Return.is_empty() {
		true => None,

		false => {
			Some(TSTypeAnnotation::boxed(
				SPAN,
				Parse_Type(Return, Allocator)?,
				&Builder,
			))
		},
	};

	Ok(TSSignature::new_ts_method_signature(
		SPAN,
		Key,
		false,
		TSMethodSignatureKind::Method,
		None,
		None,
		Parameters,
		Return_Type,
		&Builder,
	))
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
use crate::Schema::Build::Build_Params::Fn as Build_Params;
use crate::Schema::Build::Parse_Type::Fn as Parse_Type;
