//! # Schema::Fixture: procedural TypeScript fixture generator
//!
//! ## Contract
//!
//! - `Fn(<Model>, <Out>) -> Result<usize, String>`: writes
//!   `<Out>/languageFeatures.ts` and `<Out>/extHost.api.impl.ts` and returns
//!   the emitted declaration count (interface fields + interface methods +
//!   `languages` methods), matching `Schema::Operation::Fn::Fn`.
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
//!   render it with `oxc_codegen` (mechanism: `Language_Features_With_Prelude`,
//!   `Ext_Host_With_Prelude`).
//! - `MUST` validate generated TypeScript with Rest/OXC before writing anything
//!   (`Check_Source`) and type-check both fixtures through the shared
//!   `Syntactic::TypeScript::Validate::Gate::Fn` with a minimal ambient prelude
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

#[path = "Fixture/Feature.rs"]
pub mod Feature;

#[path = "Fixture/Build.rs"]
pub mod Build;

#[path = "Fixture/Text.rs"]
pub mod Text;

/// Generates both fixture files into `Out`.
///
/// Writes `languageFeatures.ts` and `extHost.api.impl.ts`. Returns the number
/// of emitted declarations (interface fields + interface methods + `languages`
/// methods), matching `Schema::Operation::Fn::Fn`.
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

	crate::Schema::Operation::Check_Source::Fn(&Features, &Features_Path)?;

	crate::Schema::Operation::Check_Source::Fn(&ExtHost, &ExtHost_Path)?;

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

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::{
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
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::Codegen::{Codegen, Context, Gen};
use Syntactic::TypeScript::Oxc::{SPAN, SourceType};

use crate::Schema::{
	Fixture::{
		Build::Gate_Fixture::Fn as Gate_Fixture,
		Feature::{
			Ext_Host_With_Prelude::Fn as Ext_Host_With_Prelude,
			Language_Features_With_Prelude::Fn as Language_Features_With_Prelude,
		},
	},
	Shape::Model::Struct as Model,
};
