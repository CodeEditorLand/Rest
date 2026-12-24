//! # Schema::Protocol::Parse::Protocol_Collector::Main_Context: Main_Context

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
use crate::Schema::Protocol::Parse::Shape_Argument::Fn as Shape_Argument;
use crate::Schema::Protocol::Parse::String_Argument::Fn as String_Argument;
use super::Struct;


impl<'a> Struct<'a> {
	/// Reads `key: createProxyIdentifier<Shape>('Name')` entries.
	pub(crate) fn Main_Context(
		Object:&ObjectExpression<'a>,

		Out:&mut Vec<(String, String, String)>,
	) {
		for Property in &Object.properties {
			let ObjectPropertyKind::ObjectProperty(Property) = Property else {
				continue;
			};

			let Some(Context_Key) = crate::Schema::Collect::Key_Name::Fn(&Property.key) else {
				continue;
			};

			if !Context_Key.starts_with("MainThread") {
				continue;
			}

			let Expression::CallExpression(Call) = &Property.value else {
				continue;
			};

			let Some(Shape) = Shape_Argument(Call) else {
				continue;
			};

			let Some(Name) = String_Argument(Call) else {
				continue;
			};

			Out.push((Context_Key, Shape, Name));
		}
	}
}
