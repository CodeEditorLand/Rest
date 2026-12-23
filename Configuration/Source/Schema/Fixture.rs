//! # Schema::Fixture: procedural TypeScript fixture generator
//!
//! ## Contract
//!
//! - `Fn(<Model>, <Out>) -> Result<usize, String>`: writes
//!   `<Out>/languageFeatures.ts` and `<Out>/extHost.api.impl.ts` and returns
//!   the emitted declaration count (interface fields + interface methods +
//!   `languages` methods), matching `Schema::Fn`.
//! - `Texts(<Model>) -> Result<Vec<(&'static str, String)>, String>`: returns
//!   the same two `(file name, text)` pairs without writing them.
//! - `Language_Features(<Model>) -> Result<String, String>`: emits `type
//!   LanguageFeatureRegistry<T> = unknown;`, one provider type alias per
//!   distinct field type argument in field order, and every `Model.Interfaces`
//!   declaration with its `readonly` fields and method signatures.
//! - `Ext_Host(<Model>) -> Result<String, String>`: emits the `vscode` /
//!   `extHostLanguageFeatures` / `extension` / `checkSelector` declarations
//!   plus the `languages` object with every `Model.Methods` signature and its
//!   `Target` calls.
//! - `Without_Field(<Model>, <Name>) -> Model`: returns a copy of the model
//!   with every interface field named `<Name>` removed.
//! - `MUST` build every generated declaration as an OXC AST node from the
//!   structured `Model` (`Method.Params`, `Method.Return`, `Field.Type`) and
//!   render it with `oxc_codegen`; no `Hosted::TS` string builder remains
//!   (mechanism: `Language_Features_With_Prelude`, `Ext_Host_With_Prelude`).
//! - `MUST` validate generated TypeScript with Rest/OXC before writing anything
//!   (`Check_Source`) and type-check both fixtures through the shared
//!   `Syntactic::TypeScript::Validate::Gate` with a minimal ambient prelude
//!   that declares the external type names (mechanism: `Gate_Fixture`).
//! - Refuses a model with no interface (mechanism: `Result`).
//! - Refuses a field type that is not `LanguageFeatureRegistry<T>` with a
//!   non-empty type argument (mechanism: `Result` naming the field).
//! - Refuses generated TypeScript that does not parse or type-check (mechanism:
//!   `Result` naming the file and diagnostics; nothing is written).
//!
//! ## Limits
//!
//! - `Texts`, `Language_Features` and `Ext_Host` render through OXC but do not
//!   run the Rest/OXC parse check or the tsrs Gate; only `Fn` validates before
//!   writing.
//! - `Without_Field` drops matching fields from every interface and leaves
//!   methods and `API` untouched.
//! - Provider aliases are emitted in first-seen field order, not sorted.
//! - The Gate prelude declares external type names (`vscode.*` and missing bare
//!   names) as `unknown`; the emitted fixture text is unchanged and is a
//!   fragment of the vendored Editor tree, not a self-contained module.
//! - Output formatting is OXC codegen formatting: interfaces are multi-line and
//!   an object literal with exactly one method property is single-line (`{
//!   method(...) { ... } }`), while two or more properties are multi-line.
//! - Method parameter names are emitted as identifiers; a destructured
//!   parameter pattern is not rebuilt as a pattern.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use oxc_allocator::Allocator;
use oxc_ast::{
	ast::{
		BindingIdentifier,
		BindingPattern,
		Expression,
		Function,
		FunctionBody,
		FunctionType,
		IdentifierName,
		ObjectMethodKind,
		ObjectPropertyKind,
		Program,
		PropertyKey,
		Statement,
		TSInterfaceBody,
		TSInterfaceHeritage,
		TSSignature,
		TSType,
		TSTypeAnnotation,
		TSTypeName,
		TSTypeReference,
	},
	builder::AstBuilder,
};
use oxc_ast_visit::{Visit, walk};
use oxc_codegen::{Codegen, Context, Gen};
use oxc_span::{SPAN, SourceType};

use super::Model;

/// Generates both fixture files into `Out`.
///
/// Writes `languageFeatures.ts` and `extHost.api.impl.ts`. Returns the number
/// of emitted declarations (interface fields + interface methods + `languages`
/// methods), matching `Schema::Fn`.
///
/// # Errors
///
/// Returns an `Err` when the model has no interface, a field type is not
/// `LanguageFeatureRegistry<T>` with a type argument, generated TypeScript
/// does not parse or type-check, or the output directory or files cannot be
/// written.
pub fn Fn(Model:&Model, Out:&Path) -> Result<usize, String> {
	let (Features, Features_Prelude) = Language_Features_With_Prelude(Model)?;

	let (ExtHost, ExtHost_Prelude) = Ext_Host_With_Prelude(Model)?;

	let Features_Path = Out.join("languageFeatures.ts");

	let ExtHost_Path = Out.join("extHost.api.impl.ts");

	crate::Schema::Check_Source(&Features, &Features_Path)?;

	crate::Schema::Check_Source(&ExtHost, &ExtHost_Path)?;

	Gate_Fixture(
		"languageFeatures.ts",
		&Features,
		&Features_Prelude,
		&Features_Path,
	)?;

	Gate_Fixture(
		"extHost.api.impl.ts",
		&ExtHost,
		&ExtHost_Prelude,
		&ExtHost_Path,
	)?;

	Hosted::File::Ensure::Fn(Out)?;

	Hosted::File::Write::Fn(&Features_Path, &Features)?;

	Hosted::File::Write::Fn(&ExtHost_Path, &ExtHost)?;

	Ok(Model
		.Interfaces
		.iter()
		.map(|Interface| Interface.Fields.len() + Interface.Methods.len())
		.sum::<usize>()
		+ Model.Methods.len())
}

/// Returns `(file name, text)` pairs for both generated fixtures without
/// writing them.
///
/// # Errors
///
/// Returns an `Err` under the same model conditions as `Fn`, except the parse
/// check, tsrs Gate and file writes.
pub fn Texts(Model:&Model) -> Result<Vec<(&'static str, String)>, String> {
	Ok(vec![
		("languageFeatures.ts", Language_Features(Model)?),
		("extHost.api.impl.ts", Ext_Host(Model)?),
	])
}

/// Returns a copy of `Model` with every interface field named `Name` removed.
pub fn Without_Field(Model:&Model, Name:&str) -> Model {
	let mut Filtered = Model.clone();

	for Interface in &mut Filtered.Interfaces {
		Interface.Fields.retain(|Field| Field.Name != Name);
	}

	Filtered
}

/// Builds the `languageFeatures.ts` fixture text from `Model.Interfaces`.
///
/// # Errors
///
/// Returns an `Err` when the model has no interface or a field type is not
/// `LanguageFeatureRegistry<T>` with a type argument.
pub fn Language_Features(Model:&Model) -> Result<String, String> {
	Ok(Language_Features_With_Prelude(Model)?.0)
}

/// Builds `languageFeatures.ts` and its Gate ambient prelude from one OXC AST.
fn Language_Features_With_Prelude(
	Model:&Model,
) -> Result<(String, String), String> {
	if Model.Interfaces.is_empty() {
		return Err("schema model has no interface".to_string());
	}

	let Providers = Provider_Types(Model)?;

	let Allocator = Allocator::default();

	let Builder = AstBuilder::new(&Allocator);

	let Parsed = Syntactic::TypeScript::Parse::Fn(
		&Allocator,
		"type LanguageFeatureRegistry<T> = unknown;",
		SourceType::ts(),
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"languageFeatures.ts: parse errors: {}",
			Syntactic::TypeScript::Parse::Diagnostics(&Parsed).join("; ")
		));
	}

	let mut Program = Parsed.program;

	for Provider in &Providers {
		Program.body.push(Statement::new_ts_type_alias_declaration(
			SPAN,
			BindingIdentifier::new(
				SPAN,
				Allocator.alloc_str(Provider),
				&Builder,
			),
			None,
			TSType::new_ts_unknown_keyword(SPAN, &Builder),
			false,
			&Builder,
		));
	}

	for Interface in &Model.Interfaces {
		let mut Members:oxc_allocator::Vec<'_, TSSignature<'_>> =
			oxc_allocator::Vec::new_in(&Builder);

		for Field in &Interface.Fields {
			let Type = super::Parse_Type(&Field.Type, &Allocator)?;

			Members.push(TSSignature::new_ts_property_signature(
				SPAN,
				false,
				Field.Readonly,
				PropertyKey::new_static_identifier(
					SPAN,
					Allocator.alloc_str(&Field.Name),
					&Builder,
				),
				Some(TSTypeAnnotation::boxed(SPAN, Type, &Builder)),
				&Builder,
			));
		}

		for Method in &Interface.Methods {
			Members.push(super::Build_Method_Signature(
				&Method.Name,
				&Method.Params,
				&Method.Return,
				&Allocator,
			)?);
		}

		let Extends:oxc_allocator::Vec<'_, TSInterfaceHeritage<'_>> =
			oxc_allocator::Vec::new_in(&Builder);

		Program.body.push(Statement::new_ts_interface_declaration(
			SPAN,
			BindingIdentifier::new(
				SPAN,
				Allocator.alloc_str(&Interface.Name),
				&Builder,
			),
			None,
			Extends,
			TSInterfaceBody::boxed(SPAN, Members, &Builder),
			false,
			&Builder,
		));
	}

	let Prelude = Ambient_Prelude(&Program);

	let Code = Codegen::new().build(&Program).code;

	Ok((Code, Prelude))
}

/// Builds the `extHost.api.impl.ts` fixture text from `Model.Methods`.
pub fn Ext_Host(Model:&Model) -> Result<String, String> {
	Ok(Ext_Host_With_Prelude(Model)?.0)
}

/// Builds `extHost.api.impl.ts` and its Gate ambient prelude from one OXC AST.
fn Ext_Host_With_Prelude(Model:&Model) -> Result<(String, String), String> {
	let Allocator = Allocator::default();

	let Skeleton = concat!(
		"declare const vscode:any;\n",
		"declare const extHostLanguageFeatures:any;\n",
		"declare const extension:any;\n",
		"declare function checkSelector(selector: any):any;\n",
		"const languages: typeof vscode.languages = {};\n",
	);

	let Parsed = Syntactic::TypeScript::Parse::Fn(
		&Allocator,
		Skeleton,
		SourceType::ts(),
	);

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"extHost.api.impl.ts: parse errors: {}",
			Syntactic::TypeScript::Parse::Diagnostics(&Parsed).join("; ")
		));
	}

	let mut Program = Parsed.program;

	{
		let Object = Find_Languages_Object(&mut Program).ok_or_else(|| {
			String::from("extHost.api.impl.ts: languages object not found")
		})?;

		for Method in &Model.Methods {
			Object.push(Build_Method_Property(Method, &Allocator)?);
		}
	}

	let Prelude = Ambient_Prelude(&Program);

	let Code = Codegen::new().build(&Program).code;

	Ok((Code, Prelude))
}

/// Builds one `languages` object method from a structured `Method`.
fn Build_Method_Property<'a>(
	Method:&super::Method,

	Allocator:&'a Allocator,
) -> Result<ObjectPropertyKind<'a>, String> {
	let Builder = AstBuilder::new(Allocator);

	let Params = super::Build_Params(&Method.Params, Allocator)?;

	let Return_Type = match Method.Return.is_empty() {
		true => None,

		false => {
			Some(TSTypeAnnotation::boxed(
				SPAN,
				super::Parse_Type(&Method.Return, Allocator)?,
				&Builder,
			))
		},
	};

	let mut Statements:oxc_allocator::Vec<'a, Statement<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	if Method.Target.is_empty() {
		Statements.push(Statement::new_return_statement(
			SPAN,
			Some(Expression::new_identifier(
				SPAN,
				Allocator.alloc_str("undefined"),
				&Builder,
			)),
			&Builder,
		));
	} else {
		for (Index, Each) in Method.Target.iter().enumerate() {
			let Callee = Expression::new_static_member_expression(
				SPAN,
				Expression::new_identifier(
					SPAN,
					Allocator.alloc_str("extHostLanguageFeatures"),
					&Builder,
				),
				IdentifierName::new(SPAN, Allocator.alloc_str(Each), &Builder),
				false,
				&Builder,
			);

			let Arguments:oxc_allocator::Vec<'a, oxc_ast::ast::Argument<'a>> =
				oxc_allocator::Vec::new_in(&Builder);

			let Call = Expression::new_call_expression(
				SPAN, Callee, None, Arguments, false, &Builder,
			);

			if Index + 1 == Method.Target.len() {
				Statements.push(Statement::new_return_statement(
					SPAN,
					Some(Call),
					&Builder,
				));
			} else {
				Statements.push(Statement::new_expression_statement(
					SPAN, Call, &Builder,
				));
			}
		}
	}

	let Directives:oxc_allocator::Vec<'a, oxc_ast::ast::Directive<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	let Body = FunctionBody::boxed(SPAN, Directives, Statements, &Builder);

	let Method_Function = Function::boxed(
		SPAN,
		FunctionType::FunctionExpression,
		None,
		false,
		false,
		false,
		None,
		None,
		Params,
		Return_Type,
		Some(Body),
		&Builder,
	);

	let Key = PropertyKey::new_static_identifier(
		SPAN,
		Allocator.alloc_str(&Method.Name),
		&Builder,
	);

	Ok(ObjectPropertyKind::new_method_property(
		SPAN,
		ObjectMethodKind::Method,
		Key,
		Method_Function,
		&Builder,
	))
}

/// Finds the `languages` object's property list in the parsed skeleton.
fn Find_Languages_Object<'a, 'b>(
	Program:&'b mut Program<'a>,
) -> Option<&'b mut oxc_allocator::Vec<'a, ObjectPropertyKind<'a>>> {
	for Statement in &mut Program.body {
		if let Statement::VariableDeclaration(Decl) = Statement {
			for Declarator in &mut Decl.declarations {
				if let BindingPattern::BindingIdentifier(ID) = &Declarator.id {
					if ID.name.as_str() == "languages" {
						if let Some(Expression::ObjectExpression(Object)) =
							&mut Declarator.init
						{
							return Some(&mut Object.properties);
						}
					}
				}
			}
		}
	}

	None
}

/// Derives the unique provider type aliases from the field type arguments, in
/// field order.
fn Provider_Types(Model:&Model) -> Result<Vec<String>, String> {
	let mut Types:Vec<String> = Vec::new();

	for Interface in &Model.Interfaces {
		for Field in &Interface.Fields {
			let Some(Argument) =
				Type_Argument(&Field.Type).map_err(|Error| {
					format!(
						"field `{}` type `{}`: {Error}",
						Field.Name, Field.Type
					)
				})?
			else {
				return Err(format!(
					"field `{}` type `{}` is not LanguageFeatureRegistry<T>",
					Field.Name, Field.Type
				));
			};

			if Argument.is_empty() {
				return Err(format!(
					"field `{}` type `{}` has no provider type argument",
					Field.Name, Field.Type
				));
			}

			if !Types.iter().any(|Each| Each == &Argument) {
				Types.push(Argument);
			}
		}
	}

	Ok(Types)
}

/// Extracts `T` from `LanguageFeatureRegistry<T>` by parsing the type with
/// OXC and rendering its first type argument through OXC codegen.
fn Type_Argument(Type:&str) -> Result<Option<String>, String> {
	let Allocator = Allocator::default();

	let Parsed = super::Parse_Type(Type, &Allocator)?;

	let TSType::TSTypeReference(Reference) = Parsed else {
		return Ok(None);
	};

	let TSTypeName::IdentifierReference(Name) = &Reference.type_name else {
		return Ok(None);
	};

	if Name.name.as_str() != "LanguageFeatureRegistry" {
		return Ok(None);
	}

	let Some(Arguments) = &Reference.type_arguments else {
		return Ok(None);
	};

	let Some(First) = Arguments.params.first() else {
		return Ok(None);
	};

	let mut Codegen = Codegen::new();

	First.print(&mut Codegen, Context::default().with_typescript());

	Ok(Some(Codegen.into_source_text()))
}

/// Builds the minimal ambient prelude for either fixture's Gate:
/// `declare namespace <Name>` aliases for every qualified type reference and
/// `type <Name> = unknown;` for every undeclared bare type reference.
fn Ambient_Prelude(Program:&Program<'_>) -> String {
	let mut Declared:BTreeSet<String> = BTreeSet::new();

	for Each in &Program.body {
		match Each {
			Statement::TSTypeAliasDeclaration(Decl) => {
				Declared.insert(Decl.id.name.to_string());
			},

			Statement::TSInterfaceDeclaration(Decl) => {
				Declared.insert(Decl.id.name.to_string());
			},

			_ => {},
		}
	}

	let mut References = Type_References::default();

	References.visit_program(Program);

	let mut Lines:Vec<String> = Vec::new();

	for (Namespace, Members) in &References.Qualified {
		let Members = Members
			.iter()
			.map(|Name| Ambient_Alias(Name))
			.collect::<Vec<_>>()
			.join(" ");

		Lines.push(format!("declare namespace {Namespace} {{ {Members} }}"));
	}

	for Name in &References.Bare {
		if !Declared.contains(Name.as_str())
			&& !References.Qualified.contains_key(Name.as_str())
		{
			Lines.push(Ambient_Alias(Name));
		}
	}

	Lines.join("\n")
}

/// One ambient type alias that accepts up to four type arguments, so a
/// prelude never shadows a generic global (`Array`, `Promise`, `Thenable`).
fn Ambient_Alias(Name:&str) -> String {
	format!(
		"type {Name}<T = unknown, U = unknown, V = unknown, W = unknown> = \
		 unknown;"
	)
}

/// Type-checks one generated fixture through the shared tsrs gate, prefixing
/// the minimal ambient prelude for external type names.
fn Gate_Fixture(
	Label:&str,

	Source:&str,

	Prelude:&str,

	Path:&Path,
) -> Result<(), String> {
	let Overlay = match Prelude.is_empty() {
		true => Source.to_string(),

		false => format!("{Prelude}\n{Source}"),
	};

	Syntactic::TypeScript::Validate::Gate(Label, &Overlay, Path)
}

/// The bare and qualified type reference names of one parsed program.
#[derive(Default)]
struct Type_References {
	/// Bare type names referenced anywhere in a type position.
	Bare:BTreeSet<String>,

	/// Qualified type names by namespace (`vscode.DocumentSelector`).
	Qualified:BTreeMap<String, BTreeSet<String>>,
}

impl<'a> Visit<'a> for Type_References {
	fn visit_ts_type_reference(&mut self, It:&TSTypeReference<'a>) {
		match &It.type_name {
			TSTypeName::IdentifierReference(Name) => {
				self.Bare.insert(Name.name.to_string());
			},

			TSTypeName::QualifiedName(Qualified) => {
				if let TSTypeName::IdentifierReference(Left) = &Qualified.left {
					self.Qualified
						.entry(Left.name.to_string())
						.or_default()
						.insert(Qualified.right.name.to_string());
				}
			},

			_ => {},
		}

		walk::walk_ts_type_reference(self, It);
	}
}
