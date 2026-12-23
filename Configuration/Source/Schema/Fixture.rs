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
//! - `MUST` validate generated TypeScript with Rest/OXC before writing anything
//!   (`Check_Source`).
//! - Refuses a model with no interface (mechanism: `Result`).
//! - Refuses a field type that is not `LanguageFeatureRegistry<T>` with a
//!   non-empty type argument (mechanism: `Result` naming the field).
//! - Refuses generated TypeScript that does not parse (mechanism: `Result`
//!   naming the file and diagnostics; nothing is written).
//!
//! ## Limits
//!
//! - `Texts`, `Language_Features` and `Ext_Host` do not run the Rest/OXC parse
//!   check; only `Fn` validates before writing.
//! - `Without_Field` drops matching fields from every interface and leaves
//!   methods and `API` untouched.
//! - Provider aliases are emitted in first-seen field order, not sorted.

use std::path::Path;

use Hosted::TS;
use oxc_allocator::Allocator;
use oxc_ast::ast::{TSTypeName, TSTypeReference};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::GetSpan;

use crate::Schema::Model;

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
/// does not parse, or the output directory or files cannot be written.
pub fn Fn(Model:&Model, Out:&Path) -> Result<usize, String> {
	let Features = Language_Features(Model)?;

	let ExtHost = Ext_Host(Model)?;

	let Features_Path = Out.join("languageFeatures.ts");

	let ExtHost_Path = Out.join("extHost.api.impl.ts");

	crate::Schema::Check_Source(&Features, &Features_Path)?;

	crate::Schema::Check_Source(&ExtHost, &ExtHost_Path)?;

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
/// check and file writes.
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
	if Model.Interfaces.is_empty() {
		return Err("schema model has no interface".to_string());
	}

	let mut Header:Vec<String> =
		vec![TS::TypeAlias::Fn("LanguageFeatureRegistry<T>", "unknown")];

	for Provider in Provider_Types(Model)? {
		Header.push(TS::TypeAlias::Fn(&Provider, "unknown"));
	}

	let mut Interfaces:Vec<String> = Vec::new();

	for Interface in &Model.Interfaces {
		let mut Members:Vec<String> = Vec::new();

		for Field in &Interface.Fields {
			Members.push(TS::Field::Fn(
				&Field.Name,
				&Field.Type,
				Field.Readonly,
			));
		}

		for Method in &Interface.Methods {
			Members.push(TS::Method::Fn(&Method.Signature, None));
		}

		Interfaces
			.push(TS::Interface::Fn(&Interface.Name, &[Members.join("\n\n")]));
	}

	Ok(format!("{}\n\n{}\n", Header.join("\n\n"), Interfaces.join("\n\n")))
}

/// Builds the `extHost.api.impl.ts` fixture text from `Model.Methods`.
pub fn Ext_Host(Model:&Model) -> Result<String, String> {
	let Declares = [
		TS::Declare::Fn("const", "vscode:any"),
		TS::Declare::Fn("const", "extHostLanguageFeatures:any"),
		TS::Declare::Fn("const", "extension:any"),
		TS::Declare::Fn("function", "checkSelector(selector: any):any"),
	]
	.join("\n");

	let mut Members:Vec<String> = Vec::new();

	for Method in &Model.Methods {
		let Statements:Vec<String> = match Method.Target.as_slice() {
			[] => vec![TS::Return::Fn("undefined")],

			Target => {
				Target
					.iter()
					.enumerate()
					.map(|(Index, Each)| {
						TS::Call::Fn(
							"extHostLanguageFeatures",
							Each,
							"",
							Index + 1 == Target.len(),
						)
					})
					.collect()
			},
		};

		Members.push(TS::Method::Fn(
			&Method.Signature,
			Some(&TS::Block::Fn(&Statements)),
		));
	}

	let Languages = TS::Const::Fn(
		"languages",
		Some("typeof vscode.languages"),
		&TS::Object::Fn(&Members),
	);

	Ok(format!("{Declares}\n\n{Languages}\n"))
}

/// Derives the unique provider type aliases from the field type arguments, in
/// field order.
fn Provider_Types(Model:&Model) -> Result<Vec<String>, String> {
	let mut Types:Vec<String> = Vec::new();

	for Interface in &Model.Interfaces {
		for Field in &Interface.Fields {
			let Some(Argument) = Type_Argument(&Field.Type)? else {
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
/// OXC and slicing the type argument AST span.
fn Type_Argument(Type:&str) -> Result<Option<String>, String> {
	let Text = TS::TypeAlias::Fn("_", Type);

	let Allocator = Allocator::default();

	let Parsed =
		Parser::new(&Allocator, &Text, oxc_span::SourceType::ts()).parse();

	if let Some(Diagnostic) = Parsed.diagnostics.first() {
		return Err(format!("invalid field type `{Type}`: {Diagnostic}"));
	}

	let mut Collector = Registry_Collector { Text:&Text, Out:None };

	Collector.visit_program(&Parsed.program);

	Ok(Collector.Out)
}

/// Collects the type argument of a `LanguageFeatureRegistry<T>` reference.
struct Registry_Collector<'a> {
	/// Source text the AST spans index into.
	Text:&'a str,

	/// Extracted first type argument, when found.
	Out:Option<String>,
}

impl<'a> Visit<'a> for Registry_Collector<'a> {
	fn visit_ts_type_reference(&mut self, It:&TSTypeReference<'a>) {
		if let TSTypeName::IdentifierReference(Name) = &It.type_name {
			if Name.name.as_str() == "LanguageFeatureRegistry" {
				if let Some(Arguments) = &It.type_arguments {
					if let Some(First) = Arguments.params.first() {
						let Span = First.span();

						let Start = (Span.start as usize).min(self.Text.len());

						let End = (Span.end as usize).min(self.Text.len());

						if let Some(Slice) = self.Text.get(Start..End) {
							self.Out = Some(
								Slice
									.split_whitespace()
									.collect::<Vec<_>>()
									.join(" "),
							);
						}
					}
				}
			}
		}

		walk::walk_ts_type_reference(self, It);
	}
}
