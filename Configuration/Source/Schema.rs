//! # Schema: the VS Code TypeScript schema parser
//!
//! ## Contract
//!
//! - `Fn(<LanguageFeatures>, <ExtHost>, <Out>) -> Result<usize, String>`:
//!   derives the `vscode.d.ts` path from `ExtHost`, parses all three files and
//!   writes `<Out>/Schema.json`; returns the extracted language-feature
//!   declaration count (interface fields + interface methods + `languages`
//!   methods).
//! - `Fn_With_API(<LanguageFeatures>, <ExtHost>, <VSCodeDts>, <Out>) ->
//!   Result<usize, String>`: same, with an explicit `vscode.d.ts` path.
//! - `Model_Fn(<LanguageFeatures>, <ExtHost>) -> Result<Model, String>`: parses
//!   all three sources (deriving `vscode.d.ts` from `ExtHost`) and returns the
//!   full model including `API`.
//! - `Fn_With_Model(<Model>, <Out>) -> Result<usize, String>`: writes
//!   `<Out>/Schema.json` from an already parsed model without re-parsing, for
//!   callers that reuse one model across stages.
//! - `Parse::Fn(<LanguageFeatures>, <ExtHost>) -> Result<Model, String>`:
//!   returns the model with an empty `API`.
//! - `Parse::Fn_With_API(<LanguageFeatures>, <ExtHost>, <VSCodeDts>) ->
//!   Result<Model, String>`: returns the model including `API`.
//! - `Parse::API(<VSCodeDts>) -> Result<Vec<API::Struct>, String>`: returns the
//!   exported namespace functions sorted by `(Namespace, Name)` with overloads
//!   in source order.
//! - `Parse::Types(<VSCodeDts>) -> Result<Types, String>`: returns the
//!   `vscode.d.ts` declaration inventory (interfaces, classes, enums, aliases,
//!   events, namespaces, variables, functions).
//! - `API_Params(<Model>) -> BBTreeMap<String, Vec<API_Param>>`: maps
//!   `<Namespace>.<Name>` to the first source-order overload's parameters.
//! - `Method` carries structured `Params` (name, exact type text, optionality
//!   and rest flag from the OXC formal parameter list) and the exact `Return`
//!   type text; `Signature` is rendered from them through OXC codegen
//!   (`Render_Signature`). `API_Param` keeps its name/type/optional shape.
//! - `MUST` copy every identifier and type text verbatim from the AST; names
//!   are never guessed or normalized, so near-duplicates stay distinct.
//! - Refuses a missing or unparsable source file (mechanism: `Result` naming
//!   the path and every parse diagnostic).
//! - Refuses a missing `ILanguageFeaturesService` interface or `languages`
//!   object, or more than one of either (mechanism: `Result`), never an empty
//!   schema.
//! - Refuses a missing `declare module 'vscode'` block (mechanism: `Result`
//!   naming the path).
//!
//! ## Limits
//!
//! - No regex, line scan or token matching decides a fact; every fact comes
//!   from an OXC AST node.
//! - Only `readonly <field>: LanguageFeatureRegistry<T>` interface properties
//!   are recorded as `Field`; other properties are skipped.
//! - Interface methods are recorded by exact name; `languages` object members
//!   are recorded only when named `register*Provider`.
//! - `Method.Params` carries name, type, optionality and rest flag only;
//!   default values, `this` parameters and method type parameters are not
//!   captured.
//! - `Method.Signature` is OXC codegen output: object-literal parameter or
//!   return types render multi-line, unlike the old whitespace-collapsed slice;
//!   identifier and simple type signatures stay single-line.
//! - `API_Params` keeps only the first overload per `<Namespace>.<Name>`; every
//!   overload stays in `Model.API`.
//! - `Fn` derives `vscode.d.ts` only from the standard `extHost.api.impl.ts`
//!   layout (`<Editor>/src/vs/workbench/api/common/` ->
//!   `<Editor>/src/vscode-dts/vscode.d.ts`).
//! - `Slice` collapses whitespace and clamps out-of-range spans.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use oxc_allocator::Allocator;
use oxc_ast::{
	ast::{
		BindingPattern,
		BindingRestElement,
		CallExpression,
		Declaration,
		Expression,
		FormalParameter,
		FormalParameterKind,
		FormalParameterRest,
		FormalParameters,
		ObjectExpression,
		ObjectPropertyKind,
		PropertyKey,
		Statement,
		TSInterfaceDeclaration,
		TSMethodSignature,
		TSMethodSignatureKind,
		TSModuleBlock,
		TSNamespaceDeclaration,
		TSNamespaceDeclarationBody,
		TSPropertySignature,
		TSSignature,
		TSType,
		TSTypeAnnotation,
		TSTypeName,
		VariableDeclarator,
	},
	builder::AstBuilder,
};
use oxc_ast_visit::{Visit, walk};
use oxc_codegen::{Codegen, Context, Gen};
use oxc_span::{GetSpan, SPAN, SourceType};
use serde::{Deserialize, Serialize};

/// The derived VS Code language-feature schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Model {
	/// Interfaces parsed from `languageFeatures.ts`.
	pub Interfaces:Vec<Interface>,

	/// `languages.register*Provider` methods parsed from
	/// `extHost.api.impl.ts`.
	pub Methods:Vec<Method>,

	/// Exported namespace functions from `vscode.d.ts`, sorted by
	/// `(Namespace, Name)` with source order preserved within overloads.
	#[serde(default, rename = "api")]
	pub API:Vec<API::Struct>,

	/// Declaration inventory from `vscode.d.ts` (interfaces, classes, enums,
	/// type aliases, events, namespaces, variables, functions).
	#[serde(default)]
	pub Types:Types::Types,
}

/// One parameter of an exported VS Code API function.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct API_Param {
	/// Exact parameter identifier (or pattern text for a destructured
	/// parameter).
	pub Name:String,

	/// Exact type text from the AST (`string`, `MessageOptions`, `T[]`).
	pub Type:String,

	/// Whether the parameter can be omitted: `?` on a formal parameter, or a
	/// rest parameter (`...items: T[]`).
	pub Optional:bool,
}

/// Maps `"<Namespace>.<Name>"` to its parameter list for every API method.
///
/// Overloaded functions keep the first source-order overload here; every
/// overload remains in `Model.API`.
pub fn API_Params(Model:&Model) -> BBTreeMap<String, Vec<API_Param>> {
	let mut Map:BBTreeMap<String, Vec<API_Param>> = BBTreeMap::new();

	for API in &Model.API {
		Map.entry(format!("{}.{}", API.Namespace, API.Name))
			.or_insert_with(|| API.Params.clone());
	}

	Map
}

/// One TypeScript interface from the schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Interface {
	/// Exact interface name (`ILanguageFeaturesService`).
	pub Name:String,

	/// `readonly <field>: LanguageFeatureRegistry<T>` fields, in source order.
	pub Fields:Vec<Field>,

	/// Interface methods, in source order.
	pub Methods:Vec<Method>,
}

/// One field of an interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Field {
	/// Exact field name (`hoverProvider`, `completionProvider`, ...).
	pub Name:String,

	/// Exact field type text (`LanguageFeatureRegistry<HoverProvider>`).
	pub Type:String,

	/// Whether the source field is `readonly`.
	pub Readonly:bool,
}

/// One method, either on an interface or on the `languages` namespace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Method {
	/// Exact method name (`registerCodeActionsProvider`, ...).
	pub Name:String,

	/// Namespace the method belongs to (`languages` or the interface name).
	pub Namespace:String,

	/// Structured parameters in source order, including a trailing rest
	/// parameter.
	#[serde(default)]
	pub Params:Vec<Method_Param>,

	/// Exact return type text (`void`, `vscode.Disposable`), empty when the
	/// source has no return annotation.
	#[serde(default)]
	pub Return:String,

	/// Signature with parameters and return type, rendered through OXC codegen
	/// from `Params` and `Return`.
	pub Signature:String,

	/// `extHostLanguageFeatures.register*Provider` calls made by this method.
	#[serde(
		default,
		skip_serializing_if = "Vec::is_empty",
		rename = "targets"
	)]
	pub Target:Vec<String>,
}

/// One parameter of a schema method signature.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Method_Param {
	/// Exact parameter identifier (or pattern text for a destructured
	/// parameter).
	#[serde(default)]
	pub Name:String,

	/// Exact type text from the AST (`vscode.DocumentSelector`, `string[]`).
	#[serde(default)]
	pub Type:String,

	/// Whether the parameter can be omitted: `?` on a formal parameter, or a
	/// trailing rest parameter.
	#[serde(default)]
	pub Optional:bool,

	/// Whether the parameter is a trailing rest parameter (`...items`).
	#[serde(default)]
	pub Rest:bool,
}

/// Parses the VS Code sources into the typed schema model.
pub mod Parse {
	use super::*;

	/// Parse `LanguageFeatures` and `ExtHost` into a `Model` without API
	/// methods (`API` is empty).
	///
	/// # Errors
	///
	/// Returns an `Err` naming the path when a file is missing or unparsable,
	/// or when the interface or `languages` object is missing or duplicated.
	pub fn Fn(LanguageFeatures:&Path, ExtHost:&Path) -> Result<Model, String> {
		Parse_Pair(LanguageFeatures, ExtHost).map(|(Interfaces, Methods)| {
			Model {
				Interfaces,
				Methods,
				API:Vec::new(),
				Types:Types::Types::default(),
			}
		})
	}

	/// Parse `LanguageFeatures`, `ExtHost` and `VSCodeDts` into a `Model`.
	///
	/// # Errors
	///
	/// Returns an `Err` under the same conditions as `Fn`, plus a missing,
	/// unparsable or module-less `VSCodeDts`.
	pub fn Fn_With_API(
		LanguageFeatures:&Path,

		ExtHost:&Path,

		VSCodeDts:&Path,
	) -> Result<Model, String> {
		let (Interfaces, Methods) = Parse_Pair(LanguageFeatures, ExtHost)?;

		let API = API(VSCodeDts)?;

		Ok(Model { Interfaces, Methods, API, Types:Types(VSCodeDts)? })
	}

	/// Parse only the exported namespace functions from `vscode.d.ts`,
	/// sorted by `(Namespace, Name)` with overloads in source order.
	///
	/// # Errors
	///
	/// Returns an `Err` naming the path when the file is missing or unparsable,
	/// or when no `declare module 'vscode'` block exists.
	pub fn API(VSCodeDts:&Path) -> Result<Vec<super::API::Struct>, String> {
		let Text = Hosted::File::Read::Fn(VSCodeDts)
			.map_err(|Error| format!("{}: {}", VSCodeDts.display(), Error))?;

		super::API::Parse::Fn(&Text, VSCodeDts)
	}

	/// Parse the declaration inventory from `vscode.d.ts`.
	///
	/// # Errors
	///
	/// Returns an `Err` naming the path when the file is missing or unparsable,
	/// or when no `declare module 'vscode'` block exists.
	pub fn Types(VSCodeDts:&Path) -> Result<super::Types::Types, String> {
		let Text = Hosted::File::Read::Fn(VSCodeDts)
			.map_err(|Error| format!("{}: {}", VSCodeDts.display(), Error))?;

		super::Types::Parse::Fn(&Text, VSCodeDts)
	}

	/// Shared two-file parse for `languageFeatures.ts` and
	/// `extHost.api.impl.ts`.
	fn Parse_Pair(
		LanguageFeatures:&Path,

		ExtHost:&Path,
	) -> Result<(Vec<Interface>, Vec<Method>), String> {
		let FeaturesText =
			Hosted::File::Read::Fn(LanguageFeatures).map_err(|Error| {
				format!("{}: {}", LanguageFeatures.display(), Error)
			})?;

		let Features = Parse_Features(&FeaturesText, LanguageFeatures)?;

		let ExtHostText = Hosted::File::Read::Fn(ExtHost)
			.map_err(|Error| format!("{}: {}", ExtHost.display(), Error))?;

		Ok((vec![Features], Parse_ExtHost(&ExtHostText, ExtHost)?))
	}
}

/// Parses the VS Code schema and writes `<Out>/Schema.json`.
///
/// The `vscode.d.ts` path is derived from `ExtHost`'s standard location
/// (`<Editor>/src/vs/workbench/api/common/extHost.api.impl.ts` ->
/// `<Editor>/src/vscode-dts/vscode.d.ts`). Returns the number of extracted
/// language-feature declarations (interface fields + interface methods +
/// `languages` methods); API functions are stored in `Model.API`.
///
/// # Errors
///
/// Returns an `Err` when the `vscode.d.ts` path cannot be derived, a source
/// file is missing or unparsable, a required interface or object is missing or
/// duplicated, or `<Out>/Schema.json` cannot be written.
pub fn Fn(
	LanguageFeatures:&Path,

	ExtHost:&Path,

	Out:&Path,
) -> Result<usize, String> {
	let VSCodeDts = VSCode_Dts(ExtHost)?;

	Fn_With_API(LanguageFeatures, ExtHost, &VSCodeDts, Out)
}

/// Parses the VS Code schema with an explicit `vscode.d.ts` path and writes
/// `<Out>/Schema.json`.
///
/// Returns the number of extracted language-feature declarations (interface
/// fields + interface methods + `languages` methods); API functions are stored
/// in `Model.API`.
///
/// # Errors
///
/// Returns an `Err` when a source file is missing or unparsable, a required
/// interface or object is missing or duplicated, or `<Out>/Schema.json` cannot
/// be written.
pub fn Fn_With_API(
	LanguageFeatures:&Path,

	ExtHost:&Path,

	VSCodeDts:&Path,

	Out:&Path,
) -> Result<usize, String> {
	let Model = Parse::Fn_With_API(LanguageFeatures, ExtHost, VSCodeDts)?;

	Fn_With_Model(&Model, Out)
}

/// Parses all three VS Code sources, deriving `vscode.d.ts` from `ExtHost`,
/// and returns the model including `API`.
///
/// # Errors
///
/// Returns an `Err` under the same conditions as `Fn_With_API`.
pub fn Model_Fn(
	LanguageFeatures:&Path,

	ExtHost:&Path,
) -> Result<Model, String> {
	let VSCodeDts = VSCode_Dts(ExtHost)?;

	Parse::Fn_With_API(LanguageFeatures, ExtHost, &VSCodeDts)
}

/// Writes `<Out>/Schema.json` from an already parsed model and returns the
/// extracted language-feature declaration count.
///
/// # Errors
///
/// Returns an `Err` when `<Out>/Schema.json` cannot be written.
pub fn Fn_With_Model(Model:&Model, Out:&Path) -> Result<usize, String> {
	Hosted::File::Ensure::Fn(Out)?;

	Hosted::JSON::Write::Fn(&Out.join("Schema.json"), Model)?;

	Ok(Model
		.Interfaces
		.iter()
		.map(|Each| Each.Fields.len() + Each.Methods.len())
		.sum::<usize>()
		+ Model.Methods.len())
}

/// Derives the vendored `vscode.d.ts` path from an `extHost.api.impl.ts` path.
fn VSCode_Dts(ExtHost:&Path) -> Result<PathBuf, String> {
	let Source = ExtHost.ancestors().nth(5).ok_or_else(|| {
		format!("cannot derive vscode.d.ts from {}", ExtHost.display())
	})?;

	Ok(Source.join("vscode-dts").join("vscode.d.ts"))
}

/// Parse `ILanguageFeaturesService` from `languageFeatures.ts`.
fn Parse_Features(Text:&str, Path:&Path) -> Result<Interface, String> {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File(
		&Allocator,
		Text,
		&Path.to_string_lossy(),
	);

	Check_Diagnostics(&Parsed.diagnostics, Path)?;

	let mut Collector =
		Interface_Collector { Text, Out:Vec::new(), Error:None };

	Collector.visit_program(&Parsed.program);

	if let Some(Error) = Collector.Error {
		return Err(format!("{}: {Error}", Path.display()));
	}

	match Collector.Out.len() {
		1 => Ok(Collector.Out.remove(0)),

		0 => {
			Err(format!(
				"interface ILanguageFeaturesService not found in {}",
				Path.display()
			))
		},

		Count => {
			Err(format!(
				"expected one interface ILanguageFeaturesService in {}, found \
				 {}",
				Path.display(),
				Count
			))
		},
	}
}

/// Parse the `languages` namespace object from `extHost.api.impl.ts`.
fn Parse_ExtHost(Text:&str, Path:&Path) -> Result<Vec<Method>, String> {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File(
		&Allocator,
		Text,
		&Path.to_string_lossy(),
	);

	Check_Diagnostics(&Parsed.diagnostics, Path)?;

	let mut Collector =
		Languages_Collector { Text, Out:Vec::new(), Error:None };

	Collector.visit_program(&Parsed.program);

	if let Some(Error) = Collector.Error {
		return Err(format!("{}: {Error}", Path.display()));
	}

	match Collector.Out.len() {
		1 => Ok(Collector.Out.remove(0)),

		0 => {
			Err(format!(
				"languages namespace object not found in {}",
				Path.display()
			))
		},

		Count => {
			Err(format!(
				"expected one languages namespace object in {}, found {}",
				Path.display(),
				Count
			))
		},
	}
}

/// Exported `vscode.d.ts` API function parsing.
pub mod API;

/// Declaration and shape inventory parsing.
pub mod Inventory;

/// `extHost.protocol.ts` channel and signature parsing.
pub mod Protocol;

/// `vscode.d.ts` declaration inventory parsing.
pub mod Types;

/// Unified parse of all VS Code schema sources.
pub mod Unified;

/// Procedural TypeScript fixture generator.
pub mod Fixture;

/// Refuse a parse with diagnostics, naming the file and every diagnostic.
fn Check_Diagnostics<T:std::fmt::Display>(
	Diagnostics:&[T],

	Path:&Path,
) -> Result<(), String> {
	if Diagnostics.is_empty() {
		return Ok(());
	}

	let Errors:Vec<String> =
		Diagnostics.iter().map(|Each| Each.to_string()).collect();

	Err(format!("{}: parse errors: {}", Path.display(), Errors.join("; ")))
}

/// Parses TypeScript source with Rest/OXC and refuses diagnostics, naming the
/// file.
///
/// # Errors
///
/// Returns an `Err` naming the file and every parse diagnostic.
pub(crate) fn Check_Source(Text:&str, Path:&Path) -> Result<(), String> {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File(
		&Allocator,
		Text,
		&Path.to_string_lossy(),
	);

	Check_Diagnostics(&Parsed.diagnostics, Path)
}

/// Collects the `ILanguageFeaturesService` interface declaration.
struct Interface_Collector<'a> {
	/// Source text the AST spans index into.
	Text:&'a str,

	/// Collected interface declarations, in source order.
	Out:Vec<Interface>,

	/// First signature-rendering refusal, when one occurred.
	Error:Option<String>,
}

impl<'a> Visit<'a> for Interface_Collector<'a> {
	fn visit_ts_interface_declaration(
		&mut self,

		It:&TSInterfaceDeclaration<'a>,
	) {
		if It.id.name.as_str() != "ILanguageFeaturesService" {
			return;
		}

		let Name = It.id.name.to_string();

		let mut Fields:Vec<Field> = Vec::new();

		let mut Methods:Vec<Method> = Vec::new();

		for Member in &It.body.body {
			match Member {
				TSSignature::TSPropertySignature(Property) => {
					Property_Field(Property, self.Text, &mut Fields);
				},

				TSSignature::TSMethodSignature(Method) => {
					match Method_Signature(Method, self.Text, &Name) {
						Ok(Some(Each)) => Methods.push(Each),

						Ok(None) => {},

						Err(Error) => {
							self.Error = Some(Error);

							return;
						},
					}
				},

				_ => {},
			}
		}

		self.Out.push(Interface { Name, Fields, Methods });
	}
}

/// Adds one `readonly <field>: LanguageFeatureRegistry<T>` field.
fn Property_Field(
	Property:&TSPropertySignature<'_>,

	Text:&str,

	Out:&mut Vec<Field>,
) {
	let Some(Name) = Key_Name(&Property.key) else {
		return;
	};

	let Some(Annotation) = &Property.type_annotation else {
		return;
	};

	if !Property.readonly || !Is_Registry(&Annotation.type_annotation) {
		return;
	}

	Out.push(Field {
		Name,

		Type:Slice(Text, Annotation.type_annotation.span()),

		Readonly:Property.readonly,
	});
}

/// Reads one interface method signature into a structured `Method`.
fn Method_Signature(
	Method:&TSMethodSignature<'_>,

	Text:&str,

	Namespace:&str,
) -> Result<Option<Method>, String> {
	let Some(Name) = Key_Name(&Method.key) else {
		return Ok(None);
	};

	Method_From(
		&Name,
		Namespace,
		&Method.params,
		Method.return_type.as_deref(),
		Text,
	)
	.map(Some)
}

/// Builds one structured method from its name, formal parameters, return type
/// and source text; the signature is rendered through OXC codegen.
fn Method_From(
	Name:&str,

	Namespace:&str,

	Params:&FormalParameters<'_>,

	Return_Type:Option<&TSTypeAnnotation<'_>>,

	Text:&str,
) -> Result<Method, String> {
	let Structured = API::Params::Method_Fn(Params, Text);

	let Return = Return_Text(Return_Type, Text);

	let Signature = Render_Signature(Name, &Structured, &Return)?;

	Ok(Method {
		Name:Name.to_string(),

		Namespace:Namespace.to_string(),

		Params:Structured,

		Return,

		Signature,

		Target:Vec::new(),
	})
}

/// Collects the `languages` namespace object and its `register*Provider`
/// methods.
struct Languages_Collector<'a> {
	/// Source text the AST spans index into.
	Text:&'a str,

	/// Collected method lists, one per `languages` object found.
	Out:Vec<Vec<Method>>,

	/// First signature-rendering refusal, when one occurred.
	Error:Option<String>,
}

impl<'a> Visit<'a> for Languages_Collector<'a> {
	fn visit_variable_declarator(&mut self, It:&VariableDeclarator<'a>) {
		let BindingPattern::BindingIdentifier(ID) = &It.id else {
			walk::walk_variable_declarator(self, It);

			return;
		};

		if ID.name.as_str() != "languages" {
			walk::walk_variable_declarator(self, It);

			return;
		}

		let Some(Expression::ObjectExpression(Object)) = &It.init else {
			walk::walk_variable_declarator(self, It);

			return;
		};

		match Languages_Methods(Object, self.Text) {
			Ok(Methods) => self.Out.push(Methods),

			Err(Error) => self.Error = Some(Error),
		}
	}
}

/// Reads the `register*Provider` methods out of the `languages` object.
fn Languages_Methods(
	Object:&ObjectExpression<'_>,

	Text:&str,
) -> Result<Vec<Method>, String> {
	let mut Methods:Vec<Method> = Vec::new();

	for Property in &Object.properties {
		match Property {
			ObjectPropertyKind::MethodProperty(MethodProperty) => {
				let Some(Name) = Key_Name(&MethodProperty.key) else {
					continue;
				};

				if !Is_Register_Provider(&Name) {
					continue;
				}

				let mut Each = Method_From(
					&Name,
					"languages",
					&MethodProperty.value.params,
					MethodProperty.value.return_type.as_deref(),
					Text,
				)?;

				let mut Collector = Target_Collector { Target:Vec::new() };

				if let Some(Body) = &MethodProperty.value.body {
					Collector.visit_function_body(Body);
				}

				Each.Target = Collector.Target;

				Methods.push(Each);
			},

			ObjectPropertyKind::ObjectProperty(Property) => {
				let Some(Name) = Key_Name(&Property.key) else {
					continue;
				};

				if !Is_Register_Provider(&Name) {
					continue;
				}

				match &Property.value {
					Expression::ArrowFunctionExpression(Arrow) => {
						let mut Each = Method_From(
							&Name,
							"languages",
							&Arrow.params,
							Arrow.return_type.as_deref(),
							Text,
						)?;

						let mut Collector =
							Target_Collector { Target:Vec::new() };

						Collector.visit_arrow_function_expression(Arrow);

						Each.Target = Collector.Target;

						Methods.push(Each);
					},

					Expression::FunctionExpression(Function) => {
						let mut Each = Method_From(
							&Name,
							"languages",
							&Function.params,
							Function.return_type.as_deref(),
							Text,
						)?;

						let mut Collector =
							Target_Collector { Target:Vec::new() };

						if let Some(Body) = &Function.body {
							Collector.visit_function_body(Body);
						}

						Each.Target = Collector.Target;

						Methods.push(Each);
					},

					_ => {},
				}
			},

			_ => {},
		}
	}

	Ok(Methods)
}

/// Reads the return type text of one method signature (without the `:`).
fn Return_Text(Return_Type:Option<&TSTypeAnnotation<'_>>, Text:&str) -> String {
	Return_Type
		.map(|Annotation| Slice(Text, Annotation.type_annotation.span()))
		.unwrap_or_default()
}

/// Renders `<Name>(<Params>): <Return>` through OXC codegen.
pub(crate) fn Render_Signature(
	Name:&str,

	Params:&[Method_Param],

	Return:&str,
) -> Result<String, String> {
	let Allocator = Allocator::default();

	let Signature = Build_Method_Signature(Name, Params, Return, &Allocator)?;

	let mut Codegen = Codegen::new();

	Signature.print(&mut Codegen, Context::default().with_typescript());

	Ok(Codegen.into_source_text())
}

/// Builds one OXC method signature from the structured name, parameters and
/// return type.
pub(crate) fn Build_Method_Signature<'a>(
	Name:&str,

	Params:&[Method_Param],

	Return:&str,

	Allocator:&'a Allocator,
) -> Result<TSSignature<'a>, String> {
	let Builder = AstBuilder::new(Allocator);

	let Key = PropertyKey::new_static_identifier(
		SPAN,
		Allocator.alloc_str(Name),
		&Builder,
	);

	let Parameters = Build_Params(Params, Allocator)?;

	let Return_Type = match Return.is_empty() {
		true => None,

		false => {
			Some(TSTypeAnnotation::boxed(
				SPAN,
				Parse_Type(Return, Allocator)?,
				&Builder,
			))
		},
	};

	Ok(TSSignature::new_ts_method_signature(
		SPAN,
		Key,
		false,
		TSMethodSignatureKind::Method,
		None,
		None,
		Parameters,
		Return_Type,
		&Builder,
	))
}

/// Builds one OXC formal parameter list from structured parameters.
pub(crate) fn Build_Params<'a>(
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

/// Parses one type text into an OXC type node.
pub(crate) fn Parse_Type<'a>(
	Text:&str,

	Allocator:&'a Allocator,
) -> Result<TSType<'a>, String> {
	let Stub = Allocator.alloc_str(&format!("type __Tail = {Text};"));

	let Parsed =
		Syntactic::TypeScript::Parse::Fn(Allocator, Stub, SourceType::ts());

	if !Parsed.diagnostics.is_empty() {
		return Err(format!("invalid type `{Text}`"));
	}

	for Each in Parsed.program.body {
		if let Statement::TSTypeAliasDeclaration(Decl) = Each {
			return Ok(Decl.unbox().type_annotation);
		}
	}

	Err(format!("no type parsed for `{Text}`"))
}

/// Collects `extHostLanguageFeatures.register*Provider` calls in a method
/// body.
struct Target_Collector {
	/// Distinct `register*Provider` method names called, in visit order.
	Target:Vec<String>,
}

impl<'a> Visit<'a> for Target_Collector {
	fn visit_call_expression(&mut self, It:&CallExpression<'a>) {
		if let Expression::StaticMemberExpression(Member) = &It.callee {
			if let Expression::Identifier(Object) = &Member.object {
				let Name = Member.property.name.as_str();

				if Object.name.as_str() == "extHostLanguageFeatures"
					&& Is_Register_Provider(Name)
					&& !self.Target.iter().any(|Each| Each == Name)
				{
					self.Target.push(Name.to_string());
				}
			}
		}

		walk::walk_call_expression(self, It);
	}
}

/// Whether a type annotation is `LanguageFeatureRegistry<T>`.
fn Is_Registry(Type:&TSType<'_>) -> bool {
	let TSType::TSTypeReference(Reference) = Type else {
		return false;
	};

	if Reference.type_arguments.is_none() {
		return false;
	}

	match &Reference.type_name {
		TSTypeName::IdentifierReference(Name) => {
			Name.name.as_str() == "LanguageFeatureRegistry"
		},

		_ => false,
	}
}

/// Whether a method name is a `register*Provider` method.
fn Is_Register_Provider(Name:&str) -> bool {
	Name.starts_with("register") && Name.ends_with("Provider")
}

/// Reads an exact property key name from the AST.
pub fn Key_Name(Key:&PropertyKey<'_>) -> Option<String> {
	match Key {
		PropertyKey::StaticIdentifier(Ident) => Some(Ident.name.to_string()),

		PropertyKey::StaticStringLiteral(Literal) => {
			Literal.value.as_str().map(|Each| Each.to_string())
		},

		_ => None,
	}
}

/// Slices a source span with whitespace collapsed.
pub fn Slice(Text:&str, Span:oxc_span::Span) -> String {
	let Start = (Span.start as usize).min(Text.len());

	let End = (Span.end as usize).min(Text.len());

	if Start >= End {
		return String::new();
	}

	Text.get(Start..End)
		.unwrap_or("")
		.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ")
}
