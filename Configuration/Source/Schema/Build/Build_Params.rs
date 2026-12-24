//! # Schema::Build::Build_Params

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
use crate::Schema::Build::Parse_Type::Fn as Parse_Type;


/// Builds one OXC formal parameter list from structured parameters.
pub(crate) fn Fn<'a>(
	Params:&[Method_Param],

	Allocator:&'a Allocator,
) -> Result<oxc_allocator::Box<'a, FormalParameters<'a>>, String> {
	let Builder = AstBuilder::new(Allocator);

	let mut Items:oxc_allocator::Vec<'a, FormalParameter<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	let mut Rest:Option<oxc_allocator::Box<'a, FormalParameterRest<'a>>> = None;

	for Param in Params {
		let Pattern = BindingPattern::new_binding_identifier(
			SPAN,
			Allocator.alloc_str(&Param.Name),
			&Builder,
		);

		let Annotation = match Param.Type.is_empty() {
			true => None,

			false => {
				Some(TSTypeAnnotation::boxed(
					SPAN,
					Parse_Type(&Param.Type, Allocator)?,
					&Builder,
				))
			},
		};

		if Param.Rest {
			let Argument = BindingRestElement::new(SPAN, Pattern, &Builder);

			let Decorators:oxc_allocator::Vec<'a, oxc_ast::ast::Decorator<'a>> =
				oxc_allocator::Vec::new_in(&Builder);

			Rest = Some(FormalParameterRest::boxed(
				SPAN, Decorators, Argument, Annotation, &Builder,
			));

			continue;
		}

		let Decorators:oxc_allocator::Vec<'a, oxc_ast::ast::Decorator<'a>> =
			oxc_allocator::Vec::new_in(&Builder);

		Items.push(FormalParameter::new(
			SPAN,
			Decorators,
			Pattern,
			Annotation,
			None,
			Param.Optional,
			None,
			false,
			false,
			&Builder,
		));
	}

	Ok(FormalParameters::boxed(
		SPAN,
		FormalParameterKind::Signature,
		Items,
		Rest,
		&Builder,
	))
}
