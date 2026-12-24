//! # Schema::Protocol::Parse::Protocol_Collector::ImplVisit: Visit for Struct


impl<'a> Visit<'a> for Struct<'a> {
	/// Collects every `*Shape` interface method signature.
	fn visit_ts_interface_declaration(
		&mut self,

		It:&TSInterfaceDeclaration<'a>,
	) {
		let Name = It.id.name.to_string();

		if !Is_Shape_Name(&Name) {
			return;
		}

		let Methods = Shape_Methods(&Name, It, self.Text);

		self.Shapes.insert(Name.clone(), Shape { Name, Methods });
	}

	/// Finds the `MainContext` object and collects its proxy identifiers.
	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		let BindingPattern::BindingIdentifier(ID) = &It.id else {
			walk::walk_variable_declarator(self, It);

			return;
		};

		if ID.name.as_str() != "MainContext" {
			walk::walk_variable_declarator(self, It);

			return;
		}

		let Some(Expression::ObjectExpression(Object)) = &It.init else {
			walk::walk_variable_declarator(self, It);

			return;
		};

		Self::Main_Context(Object, &mut self.Entries);
	}
}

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
use crate::Schema::Protocol::Parse::Is_Shape_Name::Fn as Is_Shape_Name;
use crate::Schema::Protocol::Parse::Shape_Methods::Fn as Shape_Methods;
use super::Struct;
