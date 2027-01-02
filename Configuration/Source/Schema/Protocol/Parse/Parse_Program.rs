//! # Schema::Protocol::Parse::Parse_Program: derives the protocol model from an already parsed `Program`

/// Derives the protocol model from an already parsed `Program`.
///
/// # Errors
///
/// Returns an `Err` naming the file when `MainContext` proxy identifiers are
/// absent or when a channel's shape interface is missing.
pub fn Fn<'a>(
	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,

	Text: &'a str,

	Path: &std::path::Path,
) -> Result<Protocol, String> {
	let mut Collector = Protocol_Collector {
		Text,

		Shapes: BBTreeMap::new(),

		Entries: Vec::new(),
	};

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	if Collector.Entries.is_empty() {
		return Err(format!(
			"MainContext proxy identifiers not found in {}",
			Path.display()
		));
	}

	let mut Protocol = Protocol::default();

	Protocol.Proxy_Order = Collector
		.Entries
		.iter()
		.map(|(_, Shape_Name, _)| Shape_Name.clone())
		.collect();

	// Canonical runtime channel per shape (only `MainThread` entries).
	let mut Canonical: BBTreeMap<String, String> = BBTreeMap::new();

	for (_, Shape_Name, Name) in Collector.Entries.iter() {
		Canonical.entry(Shape_Name.clone()).or_insert_with(|| Name.clone());
	}

	// Every top-level `*Shape` interface, including `ExtHost*` and `Shape2`.
	for (Shape_Name, Found) in Collector.Shapes.iter() {
		let Channel_Name = Canonical
			.get(Shape_Name)
			.cloned()
			.unwrap_or_else(|| Shape_Name.clone());

		let mut Shape_Methods: BBTreeMap<String, Host_Method> =
			BBTreeMap::new();

		for (Method_Name, mut Signature) in Found.Methods.clone() {
			Signature.Channel = Channel_Name.clone();

			Signature.Method = Method_Name.clone();

			Shape_Methods.insert(Method_Name, Signature);
		}

		Protocol.Shapes.insert(
			Shape_Name.clone(),
			Shape {
				Name: Shape_Name.clone(),
				Extends: Found.Extends.clone(),
				Methods: Shape_Methods,
			},
		);
	}

	for (Context_Key, Shape_Name, Name) in Collector.Entries {
		let Methods = Collector
			.Shapes
			.get(&Shape_Name)
			.map(|Found| Found.Methods.clone())
			.ok_or_else(|| {
				format!(
					"{}: shape interface {} for channel {} not found",
					Path.display(),
					Shape_Name,
					Name
				)
			})?;

		let mut Channel_Methods = BBTreeMap::new();

		for (Method_Name, mut Signature) in Methods {
			Signature.Channel = Name.clone();

			Signature.Method = Method_Name.clone();

			Channel_Methods.insert(Method_Name, Signature);
		}

		Protocol.Channels.insert(
			Name.clone(),
			Channel {
				Name: Name.clone(),

				Context_Key: Context_Key.clone(),

				Shape: Shape_Name,

				Methods: Channel_Methods,
			},
		);

		Protocol.Aliases.insert(Context_Key, Name.clone());

		Protocol.Aliases.insert(Name.clone(), Name);
	}

	Ok(Protocol)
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
		Protocol_Collector::ParseProtocol_Collector as Protocol_Collector,
		Shape_Methods::Fn as Shape_Methods,
	},
	SchemaProtocolRow as Protocol,
	Shape::{
		Channel::ShapeChannelRow as Channel,
		Host_Method::ShapeHost_Method as Host_Method,
		Shape::ShapeShapeRow as Shape,
	},
	Signature::Signature::Fn as Signature,
};
