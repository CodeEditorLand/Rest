//! # Schema::Protocol::Parse::Parse_Program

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
use crate::Schema::Protocol::Shape::Channel::Struct as Channel;
use crate::Schema::Protocol::Shape::Host_Method::Struct as Host_Method;
use crate::Schema::Protocol::Parse::Shape_Methods::Fn as Shape_Methods;
use crate::Schema::Protocol::Parse::Protocol_Collector::Struct as Protocol_Collector;
use crate::Schema::Protocol::Signature::Signature::Fn as Signature;
use crate::Schema::Protocol::Struct as Protocol;


/// Derives the protocol model from an already parsed `Program`.
///
/// # Errors
///
/// Returns an `Err` naming the file when `MainContext` proxy identifiers are
/// absent or when a channel's shape interface is missing.
pub fn Fn<'a>(
	Program:&oxc_ast::ast::Program<'a>,

	Text:&'a str,

	Path:&std::path::Path,
) -> Result<Protocol, String> {
	let mut Collector = Protocol_Collector {
		Text,

		Shapes:BBTreeMap::new(),

		Entries:Vec::new(),
	};

	Collector.visit_program(Program);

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
	let mut Canonical:BBTreeMap<String, String> = BBTreeMap::new();

	for (_, Shape_Name, Name) in Collector.Entries.iter() {
		Canonical.entry(Shape_Name.clone()).or_insert_with(|| Name.clone());
	}

	// Every top-level `*Shape` interface, including `ExtHost*` and `Shape2`.
	for (Shape_Name, Found) in Collector.Shapes.iter() {
		let Channel_Name = Canonical
			.get(Shape_Name)
			.cloned()
			.unwrap_or_else(|| Shape_Name.clone());

		let mut Shape_Methods:BBTreeMap<String, Host_Method> = BBTreeMap::new();

		for (Method_Name, mut Signature) in Found.Methods.clone() {
			Signature.Channel = Channel_Name.clone();

			Signature.Method = Method_Name.clone();

			Shape_Methods.insert(Method_Name, Signature);
		}

		Protocol.Shapes.insert(
			Shape_Name.clone(),
			Shape { Name:Shape_Name.clone(), Methods:Shape_Methods },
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
				Name:Name.clone(),

				Context_Key:Context_Key.clone(),

				Shape:Shape_Name,

				Methods:Channel_Methods,
			},
		);

		Protocol.Aliases.insert(Context_Key, Name.clone());

		Protocol.Aliases.insert(Name.clone(), Name);
	}

	Ok(Protocol)
}
