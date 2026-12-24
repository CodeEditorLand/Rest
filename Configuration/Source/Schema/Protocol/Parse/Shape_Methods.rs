//! # Schema::Protocol::Parse::Shape_Methods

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
use crate::Schema::Protocol::Shape::Host_Method::Struct as Host_Method;
use crate::Schema::Protocol::Signature::Signature::Fn as Signature;
use crate::Schema::Protocol::Signature::Signature_Named::Fn as Signature_Named;


/// Builds one shape's method map with exact names, flags and rich parameter
/// and type facts.
pub fn Fn(
	Shape_Name:&str,

	Interface:&TSInterfaceDeclaration<'_>,

	Text:&str,
) -> BBTreeMap<String, Host_Method> {
	let mut Methods:BBTreeMap<String, Host_Method> = BBTreeMap::new();

	for Member in &Interface.body.body {
		let TSSignature::TSMethodSignature(Method) = Member else {
			continue;
		};

		let Some(Method_Name) = crate::Schema::Collect::Key_Name::Fn(&Method.key) else {
			continue;
		};

		let mut Signature = Signature_Named(&Method_Name, Method, Text);

		Signature.Channel = Shape_Name.to_string();

		Methods.insert(Method_Name, Signature);
	}

	Methods
}
