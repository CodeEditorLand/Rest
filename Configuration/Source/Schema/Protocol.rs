//! # Schema::Schema::Protocol: `extHost.protocol.ts` channel + signature model
//!
//! ## Contract
//!
//! - `Parse(<Text>, <Path>) -> Result<Protocol, String>`: parses
//!   `extHost.protocol.ts` with Rest/OXC and derives channels, aliases, all
//!   `*Shape` interfaces (including `ExtHost*` and digit-suffixed `Shape2`) and
//!   shape method signatures.
//! - `Parse_Program(<Program>, <Text>, <Path>) -> Result<Protocol, String>`:
//!   derives the same protocol model from an already parsed AST without
//!   re-parsing, so callers collecting other module facts parse once.
//! - `Signature(<Method>, <Text>) -> Host_Method`: builds parameter and return
//!   facts from one `TSMethodSignature`.
//! - `Signature_Named(<Name>, <Method>, <Text>) -> Host_Method`: the same with
//!   the exact method name, setting `Event` (`$on*`) and `Register`
//!   (`$register*`) flags.
//! - `Shape_Methods(<Shape>, <Interface>, <Text>) -> BBTreeMap<String,
//!   Host_Method>`: builds one shape's method map with exact names, flags and
//!   rich parameter/type facts.
//! - `Collect_Shapes(<Program>, <Text>) -> BBTreeMap<String, Shape>`: collects
//!   every `*Shape` interface without requiring `MainContext`, so inventory and
//!   protocol parsing share one shape-signature collector.
//! - `Type_Name(<Name>) -> Option<String>`: reads an identifier or qualified
//!   type name's last segment.
//! - `Collect_Type_Names(<Type>, <Out>)`: recursively collects type reference
//!   names into `Out`.
//! - `MUST` read proxy identifiers from the `MainContext` object (`MainThreadX:
//!   createProxyIdentifier<MainThreadXShape>('MainThreadX')`), retaining the
//!   exact identifier string used at runtime.
//! - `MUST` record each shape method's parameter names/types/optionality/rest,
//!   generic type parameters, return type, type reference names,
//!   `optionalThenable`, `void`, `event` and `register` flags.
//! - Refuses missing `MainContext` entries or a channel whose shape interface
//!   is missing (mechanism: `Result` naming the channel and shape).
//! - Refuses unparsable source (mechanism: `Result` naming the file and
//!   diagnostics).
//!
//! ## Limits
//!
//! - `Channels`/`Aliases` cover only `MainContext` entries whose key starts
//!   with `MainThread`; `Shapes` covers every top-level `*Shape` interface
//!   (including `ExtHost*` and digit-suffixed `Shape2`).
//! - Non-method interface members and unrecognized property values are skipped.
//! - Event detection is syntactic: a method named `$on*` is flagged `Event`; no
//!   semantic Event type analysis is performed.

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use oxc_allocator::Allocator;
use oxc_ast::ast::{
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
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::{GetSpan, Span};
use serde::{Deserialize, Serialize};

/// The parsed proxy identifier table and channel signatures.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Protocol {
	/// Canonical channel identifier -> channel info.
	#[serde(default)]
	pub Channels:BBTreeMap<String, Channel>,

	/// Context key / alias -> canonical channel identifier.
	#[serde(default)]
	pub Aliases:BBTreeMap<String, String>,

	/// Every top-level `*Shape` interface (including `ExtHost*` and `Shape2`)
	/// -> shape name and method signatures.
	#[serde(default)]
	pub Shapes:BBTreeMap<String, Shape>,

	/// `MainContext` proxy shapes in declaration order; runtime numeric
	/// channel ids are 1-based indexes into this list.
	#[serde(default)]
	pub Proxy_Order:Vec<String>,
}

/// One `*Shape` interface and its parsed method signatures.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shape {
	/// Exact shape interface name (`ExtHostLanguageFeaturesShape`, ...).
	pub Name:String,

	/// Method name -> parsed signature.
	#[serde(default)]
	pub Methods:BBTreeMap<String, Host_Method>,
}

/// One `MainThread*` channel with its shape methods.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Channel {
	/// Canonical channel identifier.
	pub Name:String,

	/// Context key used to obtain the proxy.
	pub Context_Key:String,

	/// Shape interface name backing the channel.
	pub Shape:String,

	/// Method name -> parsed host method signature.
	#[serde(default)]
	pub Methods:BBTreeMap<String, Host_Method>,
}

/// One parsed parameter of a shape method signature.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Param_Signature {
	/// Exact parameter identifier (or pattern text for a destructured
	/// parameter).
	pub Name:String,

	/// Compact type text from the annotation (`string`, `CancellationToken`).
	pub Type:String,

	/// Whether the parameter can be omitted (`?` or a trailing rest
	/// parameter).
	pub Optional:bool,

	/// Whether the parameter is a trailing rest parameter (`...items`).
	pub Rest:bool,
}

/// A parsed shape method signature from `extHost.protocol.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Host_Method {
	/// Canonical host channel identifier (or shape name for `Shapes` entries
	/// without a `MainContext` channel).
	pub Channel:String,

	/// Host method name (`$...`).
	pub Method:String,

	/// Parameter names, types, optionality and rest flag, in declaration
	/// order.
	#[serde(default)]
	pub Params:Vec<Param_Signature>,

	/// All type reference names found in parameter types, sorted/deduped.
	#[serde(default)]
	pub Param_Types:BBTreeSet<String>,

	/// Compact return type text.
	pub Return:String,

	/// All type reference names found in the return type.
	#[serde(default)]
	pub Return_Names:BBTreeSet<String>,

	/// Return is `Thenable<T | undefined>` / `Promise<T | undefined>`.
	pub Return_Optional_Thenable:bool,

	/// Return is `void` / `Thenable<void>` / `Promise<void>`.
	pub Return_Void:bool,

	/// Generic type parameters as compact source slices, in declaration order.
	#[serde(default)]
	pub Type_Params:Vec<String>,

	/// Method is an event callback (`$on*`).
	#[serde(default)]
	pub Event:bool,

	/// Method is a registration callback (`$register*`).
	#[serde(default)]
	pub Register:bool,
}

/// Parses `extHost.protocol.ts` into the protocol model.
///
/// # Errors
///
/// Returns an `Err` naming the file and diagnostics when the source does not
/// parse, when `MainContext` proxy identifiers are absent, or when a channel's
/// shape interface is missing.
pub fn Parse(Text:&str, Path:&std::path::Path) -> Result<Protocol, String> {
	let Allocator = Allocator::default();

	let Parsed = Parser::new(
		&Allocator,
		Text,
		crate::Classify::SourceType::Fn(&Path.to_string_lossy()),
	)
	.parse();

	if !Parsed.diagnostics.is_empty() {
		let Errors:Vec<String> =
			Parsed.diagnostics.iter().map(|Each| Each.to_string()).collect();

		return Err(format!(
			"{}: parse errors: {}",
			Path.display(),
			Errors.join("; ")
		));
	}

	Parse_Program(&Parsed.program, Text, Path)
}

/// Derives the protocol model from an already parsed `Program`.
///
/// # Errors
///
/// Returns an `Err` naming the file when `MainContext` proxy identifiers are
/// absent or when a channel's shape interface is missing.
pub fn Parse_Program<'a>(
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

/// Whether `Name` is a `*Shape` interface name, optionally digit-suffixed
/// (`Shape2`).
fn Is_Shape_Name(Name:&str) -> bool {
	if Name.ends_with("Shape") {
		return true;
	}

	let Trimmed = Name.trim_end_matches(|Each:char| Each.is_ascii_digit());

	Trimmed.len() < Name.len() && Trimmed.ends_with("Shape")
}

/// Collects every `*Shape` interface and its method signatures without
/// requiring `MainContext` entries.
pub fn Collect_Shapes<'a>(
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

/// Builds one shape's method map with exact names, flags and rich parameter
/// and type facts.
pub fn Shape_Methods(
	Shape_Name:&str,

	Interface:&TSInterfaceDeclaration<'_>,

	Text:&str,
) -> BBTreeMap<String, Host_Method> {
	let mut Methods:BBTreeMap<String, Host_Method> = BBTreeMap::new();

	for Member in &Interface.body.body {
		let TSSignature::TSMethodSignature(Method) = Member else {
			continue;
		};

		let Some(Method_Name) = super::Key_Name(&Method.key) else {
			continue;
		};

		let mut Signature = Signature_Named(&Method_Name, Method, Text);

		Signature.Channel = Shape_Name.to_string();

		Methods.insert(Method_Name, Signature);
	}

	Methods
}

/// Collects shape interfaces and `MainContext` entries.
struct Protocol_Collector<'a> {
	Text:&'a str,

	Shapes:BBTreeMap<String, Shape>,

	Entries:Vec<(String, String, String)>,
}

impl<'a> Visit<'a> for Protocol_Collector<'a> {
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

impl<'a> Protocol_Collector<'a> {
	/// Reads `key: createProxyIdentifier<Shape>('Name')` entries.
	fn Main_Context(
		Object:&ObjectExpression<'a>,

		Out:&mut Vec<(String, String, String)>,
	) {
		for Property in &Object.properties {
			let ObjectPropertyKind::ObjectProperty(Property) = Property else {
				continue;
			};

			let Some(Context_Key) = super::Key_Name(&Property.key) else {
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

/// Reads the shape type argument from `createProxyIdentifier<Shape>('Name')`.
fn Shape_Argument(Call:&CallExpression<'_>) -> Option<String> {
	let Arguments = Call.type_arguments.as_ref()?;

	let TSType::TSTypeReference(Reference) = Arguments.params.first()? else {
		return None;
	};

	Type_Name(&Reference.type_name)
}

/// Reads the first string literal argument from
/// `createProxyIdentifier('Name')`.
fn String_Argument(Call:&CallExpression<'_>) -> Option<String> {
	let Argument::StringLiteral(Literal) = Call.arguments.first()? else {
		return None;
	};

	Literal.value.as_str().map(|Each| Each.to_string())
}

/// Builds a host method signature from a `TSMethodSignature`.
pub fn Signature(Method:&TSMethodSignature<'_>, Text:&str) -> Host_Method {
	Signature_Named("", Method, Text)
}

/// Builds a host method signature with the exact method name, setting `Event`
/// (`$on*`) and `Register` (`$register*`) flags.
pub fn Signature_Named(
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

				super::Slice(Text, Annotation.type_annotation.span())
			},

			None => String::new(),
		};

		Param_Types.extend(Types);

		Params.push(Param_Signature {
			Name:super::API::Pattern_Name::Fn(&Param.pattern, Text),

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

				super::Slice(Text, Annotation.type_annotation.span())
			},

			None => String::new(),
		};

		Param_Types.extend(Types);

		Params.push(Param_Signature {
			Name:super::API::Pattern_Name::Fn(&Rest.rest.argument, Text),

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
				.map(|Each| super::Slice(Text, Each.span()))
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

/// Builds return type facts from the return annotation.
fn Return_Signature(
	Annotation:Option<&TSTypeAnnotation<'_>>,

	Text:&str,
) -> (String, BBTreeSet<String>, bool, bool) {
	let Some(Annotation) = Annotation else {
		return (String::new(), BBTreeSet::new(), false, false);
	};

	let Type = &Annotation.type_annotation;

	let mut Names = BBTreeSet::new();

	Collect_Type_Names(Type, &mut Names);

	let Text_Value = super::Slice(Text, Type.span());

	(
		Text_Value,
		Names,
		Thenable_Argument(Type).is_some_and(|Argument| Has_Undefined(Argument)),
		Void_Like(Type) || Thenable_Argument(Type).is_some_and(Void_Like),
	)
}

/// Returns the first type argument of `Thenable<T>` / `Promise<T>`.
fn Thenable_Argument<'a>(Type:&'a TSType<'a>) -> Option<&'a TSType<'a>> {
	let TSType::TSTypeReference(Reference) = Type else {
		return None;
	};

	let Name = Type_Name(&Reference.type_name)?;

	if Name != "Thenable" && Name != "Promise" {
		return None;
	}

	Reference.type_arguments.as_ref()?.params.first()
}

/// Whether a type is `undefined` or a union containing `undefined`.
fn Has_Undefined(Type:&TSType<'_>) -> bool {
	match Type {
		TSType::TSUndefinedKeyword(_) => true,

		TSType::TSUnionType(Union) => Union.types.iter().any(Has_Undefined),

		TSType::TSParenthesizedType(Paren) => {
			Has_Undefined(&Paren.type_annotation)
		},

		_ => false,
	}
}

/// Whether a type is `void`, or a union of only `void`/`undefined`.
fn Void_Like(Type:&TSType<'_>) -> bool {
	match Type {
		TSType::TSVoidKeyword(_) => true,

		TSType::TSUndefinedKeyword(_) => true,

		TSType::TSUnionType(Union) => Union.types.iter().all(Void_Like),

		TSType::TSParenthesizedType(Paren) => Void_Like(&Paren.type_annotation),

		_ => false,
	}
}

/// Reads a type name from an identifier or qualified name (last segment).
pub fn Type_Name(Name:&TSTypeName<'_>) -> Option<String> {
	match Name {
		TSTypeName::IdentifierReference(ID) => Some(ID.name.to_string()),

		TSTypeName::QualifiedName(Qualified) => {
			Some(Qualified.right.name.to_string())
		},

		_ => None,
	}
}

/// Collects type reference names recursively from a type node.
pub fn Collect_Type_Names(Type:&TSType<'_>, Out:&mut BBTreeSet<String>) {
	match Type {
		TSType::TSTypeReference(Reference) => {
			if let Some(Name) = Type_Name(&Reference.type_name) {
				Out.insert(Name);
			}

			if let Some(Arguments) = &Reference.type_arguments {
				for Param in &Arguments.params {
					Collect_Type_Names(Param, Out);
				}
			}
		},

		TSType::TSUnionType(Union) => {
			Collect_Union_Names(Union, Out);
		},

		TSType::TSIntersectionType(Intersection) => {
			Collect_Intersection_Names(Intersection, Out);
		},

		TSType::TSArrayType(Array) => {
			Collect_Type_Names(&Array.element_type, Out);
		},

		TSType::TSTypeOperatorType(Operator) => {
			Collect_Type_Names(&Operator.type_annotation, Out);
		},

		TSType::TSParenthesizedType(Paren) => {
			Collect_Type_Names(&Paren.type_annotation, Out);
		},

		TSType::TSTypeLiteral(Literal) => {
			for Member in &Literal.members {
				match Member {
					TSSignature::TSPropertySignature(Property) => {
						if let Some(Annotation) = &Property.type_annotation {
							Collect_Type_Names(
								&Annotation.type_annotation,
								Out,
							);
						}
					},

					TSSignature::TSMethodSignature(Method) => {
						for Param in &Method.params.items {
							if let Some(Annotation) = &Param.type_annotation {
								Collect_Type_Names(
									&Annotation.type_annotation,
									Out,
								);
							}
						}

						if let Some(Annotation) = &Method.return_type {
							Collect_Type_Names(
								&Annotation.type_annotation,
								Out,
							);
						}
					},

					_ => {},
				}
			}
		},

		TSType::TSTupleType(Tuple) => {
			for Element in &Tuple.element_types {
				if let Some(Type) = Element.as_ts_type() {
					Collect_Type_Names(Type, Out);
				}
			}
		},

		TSType::TSConditionalType(Conditional) => {
			Collect_Conditional_Names(Conditional, Out);
		},

		TSType::TSIndexedAccessType(Indexed) => {
			Collect_Type_Names(&Indexed.object_type, Out);

			Collect_Type_Names(&Indexed.index_type, Out);
		},

		TSType::TSFunctionType(Function) => {
			Collect_Function_Names(Function, Out);
		},

		_ => {},
	}
}

/// Collects names from every member of a union type.
fn Collect_Union_Names(Union:&TSUnionType<'_>, Out:&mut BBTreeSet<String>) {
	for Each in &Union.types {
		Collect_Type_Names(Each, Out);
	}
}

/// Collects names from every member of an intersection type.
fn Collect_Intersection_Names(
	Intersection:&TSIntersectionType<'_>,

	Out:&mut BBTreeSet<String>,
) {
	for Each in &Intersection.types {
		Collect_Type_Names(Each, Out);
	}
}

/// Collects names from all four branches of a conditional type.
fn Collect_Conditional_Names(
	Conditional:&TSConditionalType<'_>,

	Out:&mut BBTreeSet<String>,
) {
	Collect_Type_Names(&Conditional.check_type, Out);

	Collect_Type_Names(&Conditional.extends_type, Out);

	Collect_Type_Names(&Conditional.true_type, Out);

	Collect_Type_Names(&Conditional.false_type, Out);
}

/// Collects names from a function type's parameters and return type.
fn Collect_Function_Names(
	Function:&TSFunctionType<'_>,

	Out:&mut BBTreeSet<String>,
) {
	for Param in &Function.params.items {
		if let Some(Annotation) = &Param.type_annotation {
			Collect_Type_Names(&Annotation.type_annotation, Out);
		}
	}

	Collect_Type_Names(&Function.return_type.type_annotation, Out);
}
