//! # Schema::Protocol::Parse::Collect_Shapes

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
use crate::Schema::Protocol::Shape::Shape::Struct as Shape;
use crate::Schema::Protocol::Parse::Protocol_Collector::Struct as Protocol_Collector;


/// Collects every `*Shape` interface and its method signatures without
/// requiring `MainContext` entries.
pub fn Fn<'a>(
	Program:&oxc_ast::ast::Program<'a>,

	Text:&'a str,
) -> BBTreeMap<String, Shape> {
	let mut Collector = Protocol_Collector {
		Text,

		Shapes:BBTreeMap::new(),

		Entries:Vec::new(),
	};

	Collector.visit_program(Program);

	Collector.Shapes
}
