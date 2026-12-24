//! # Schema::Protocol::Signature::Signature_Named

use bbtree::unsync::BBTreeMap;
use bbtree::unsync::BBTreeSet;
use oxc_allocator::Allocator;
use oxc_ast::ast::Argument;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Expression;
use oxc_ast::ast::FormalParameter;
use oxc_ast::ast::ObjectExpression;
use oxc_ast::ast::ObjectPropertyKind;
use oxc_ast::ast::PropertyKey;
use oxc_ast::ast::TSConditionalType;
use oxc_ast::ast::TSFunctionType;
use oxc_ast::ast::TSInterfaceDeclaration;
use oxc_ast::ast::TSIntersectionType;
use oxc_ast::ast::TSMethodSignature;
use oxc_ast::ast::TSSignature;
use oxc_ast::ast::TSTupleElement;
use oxc_ast::ast::TSType;
use oxc_ast::ast::TSTypeAnnotation;
use oxc_ast::ast::TSTypeName;
use oxc_ast::ast::TSTypeReference;
use oxc_ast::ast::TSUnionType;
use oxc_ast::ast::VariableDeclarator;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_span::GetSpan;
use oxc_span::Span;
use serde::Deserialize;
use serde::Serialize;
use crate::Schema::Protocol::Shape::Channel::Struct as Channel;
use crate::Schema::Protocol::Shape::Param_Signature::Struct as Param_Signature;
use crate::Schema::Protocol::Shape::Host_Method::Struct as Host_Method;
use crate::Schema::Protocol::Signature::Return_Signature::Fn as Return_Signature;
use crate::Schema::Protocol::Names::Collect_Type_Names::Fn as Collect_Type_Names;


/// Builds a host method signature with the exact method name, setting `Event`
/// (`$on*`) and `Register` (`$register*`) flags.
pub fn Fn(
	Name:&str,

	Method:&TSMethodSignature<'_>,

	Text:&str,
) -> Host_Method {
	let mut Params:Vec<Param_Signature> = Vec::new();

	let mut Param_Types:BBTreeSet<String> = BBTreeSet::new();

	for Param in &Method.params.items {
		let mut Types:BBTreeSet<String> = BBTreeSet::new();

		let Type = match Param.type_annotation.as_deref() {
			Some(Annotation) => {
				Collect_Type_Names(&Annotation.type_annotation, &mut Types);

				crate::Schema::Collect::Slice::Fn(Text, Annotation.type_annotation.span())
			},

			None => String::new(),
		};

		Param_Types.extend(Types);

		Params.push(Param_Signature {
			Name:crate::Schema::API::Pattern_Name::Fn(&Param.pattern, Text),

			Type,

			Optional:Param.optional,

			Rest:false,
		});
	}

	if let Some(Rest) = &Method.params.rest {
		let mut Types:BBTreeSet<String> = BBTreeSet::new();

		let Type = match Rest.type_annotation.as_deref() {
			Some(Annotation) => {
				Collect_Type_Names(&Annotation.type_annotation, &mut Types);

				crate::Schema::Collect::Slice::Fn(Text, Annotation.type_annotation.span())
			},

			None => String::new(),
		};

		Param_Types.extend(Types);

		Params.push(Param_Signature {
			Name:crate::Schema::API::Pattern_Name::Fn(&Rest.rest.argument, Text),

			Type,

			Optional:true,

			Rest:true,
		});
	}

	let Type_Params:Vec<String> = Method
		.type_parameters
		.as_ref()
		.map(|Declaration| {
			Declaration
				.params
				.iter()
				.map(|Each| crate::Schema::Collect::Slice::Fn(Text, Each.span()))
				.collect()
		})
		.unwrap_or_default();

	let (Return, Return_Names, Return_Optional_Thenable, Return_Void) =
		Return_Signature(Method.return_type.as_deref(), Text);

	Host_Method {
		Channel:String::new(),

		Method:Name.to_string(),

		Params,

		Param_Types,

		Return,

		Return_Names,

		Return_Optional_Thenable,

		Return_Void,

		Type_Params,

		Event:Name.starts_with("$on"),

		Register:Name.starts_with("$register"),
	}
}
