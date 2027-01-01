//! # Schema::Protocol::Parse::Protocol_Collector::ImplVisit: Visit for Struct

impl<'a> Visit<'a> for ParseProtocol_Collector<'a> {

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

		let Extends = Shape_Heritage(It, self.Text);

		self.Shapes.insert(
			Name.clone(),

			Shape { Name, Extends, Methods },
		);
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

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::ast::{
			Argument,
			BindingPattern,
			CallExpression,
			Expression,
			FormalParameter,
			ObjectExpression,
			ObjectPropertyKind,
			PropertyKey,
			TSConditionalType,
			TSFunctionType,
			TSInterfaceDeclaration,
			TSIntersectionType,
			TSMethodSignature,
			TSSignature,
			TSTupleElement,
			TSType,
			TSTypeAnnotation,
			TSTypeName,
			TSTypeReference,
			TSUnionType,
			VariableDeclarator,
		},
		GetSpan,
		Span,
	},
	Traverse::{Visit, walk},
};

use serde::{Deserialize, Serialize};

use crate::Schema::Protocol::{
	Parse::{
		Is_Shape_Name::Fn as Is_Shape_Name,
		Shape_Heritage::Fn as Shape_Heritage,
		Shape_Methods::Fn as Shape_Methods,
	},
	Shape::Shape::ShapeShapeRow as Shape,
};

use super::ParseProtocol_Collector;
