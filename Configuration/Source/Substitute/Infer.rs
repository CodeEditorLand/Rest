//! # Substitute::Infer: the exports a module actually has
//!
//! ## Contract
//!
//! - `Fn(<Text>, <FilePath>) -> Result<Surface, Vec<String>>`: parses one
//!   module with OXC and records the names exported as values (`Names`), names
//!   exported as types only (`Types`), whether `default` is forwarded, and
//!   whether `export *` makes the surface open (`Opaque`).
//! - `Verify(<Contract>, <Original>, <Provider>) -> Vec<Gap>`: reports every
//!   required export a module does not establish, including a required
//!   `default` the provider lacks.
//! - Refuses a parse with errors: the diagnostics are returned, never a partial
//!   surface (mechanism: `Result`).
//! - Refuses a type export counted as a value: `export type { X }` is recorded
//!   in `Types` and never in `Names` (mechanism: `ImportOrExportKind::Type`
//!   match).
//! - Refuses to call an open surface absent: with `export *` a missing name is
//!   `Unresolved`, while a missing required `default` stays `Absent` because
//!   `export *` never forwards `default` (mechanism: `match` on `Opaque`).
//!
//! ## Limits
//!
//! - Reads the top-level statement list only; conditional exports and
//!   `module.exports` are invisible, and such a module reports `Opaque` only
//!   when it declares `export *`.
//! - `Verify` compares names only; an empty result is not a claim that the two
//!   modules behave alike.

use bbtree::unsync::BBTreeSet;

use oxc_allocator::Allocator;

use oxc_ast::ast::{
	Declaration,
	ImportOrExportKind,
	ModuleExportName,
	Statement,
};

use oxc_parser::Parser;

use super::Type;

/// The runtime export surface of one module.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Surface {

	/// Names exported as values.
	pub Names:BBTreeSet<String>,

	/// Names exported as types only.
	pub Types:BBTreeSet<String>,

	/// Whether the module forwards a `default` export.
	pub Default:bool,

	/// Whether an `export *` makes the surface open.
	pub Opaque:bool,
}

/// What one name's presence could be established as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolution {

	/// The module exports the name.
	Present,

	/// The module's surface is closed and does not export the name.
	Absent,

	/// The module's surface is open, so the name could not be refuted.
	Unresolved,
}

/// One name a contract requires and a module does not establish.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gap {

	/// `Original` or `Provider`.
	pub Side:&'static str,

	/// The export name in question.
	pub Name:String,

	/// Whether the name is absent or merely unresolved.
	pub Resolution:Resolution,
}

/// The text of one export name.
fn Name(Each:&ModuleExportName) -> String {

	match Each {
		ModuleExportName::IdentifierName(Each) => Each.name.to_string(),

		ModuleExportName::IdentifierReference(Each) => Each.name.to_string(),

		ModuleExportName::StringLiteral(Each) => {
			Each.value.as_str().unwrap_or("").to_string()
		},
	}
}

/// Record the names one declaration binds.
fn Declare(Each:&Declaration, Surface:&mut Surface) {

	match Each {
		Declaration::VariableDeclaration(Each) => {
			for Declarator in &Each.declarations {
				match &Declarator.id {
					oxc_ast::ast::BindingPattern::BindingIdentifier(Each) => {
						Surface.Names.insert(Each.name.to_string());
					},

					_ => {},
				}
			}
		},

		Declaration::FunctionDeclaration(Each) => {
			match &Each.id {
				Some(Each) => {
					Surface.Names.insert(Each.name.to_string());
				},

				None => {},
			}
		},

		Declaration::ClassDeclaration(Each) => {
			match &Each.id {
				Some(Each) => {
					Surface.Names.insert(Each.name.to_string());
				},

				None => {},
			}
		},

		Declaration::TSEnumDeclaration(Each) => {
			Surface.Names.insert(Each.id.name.to_string());
		},

		Declaration::TSTypeAliasDeclaration(Each) => {
			Surface.Types.insert(Each.id.name.to_string());
		},

		Declaration::TSInterfaceDeclaration(Each) => {
			Surface.Types.insert(Each.id.name.to_string());
		},

		_ => {},
	}
}

/// Record one specifier list, split by export kind.
fn Specifiers(
	Each:&[oxc_ast::ast::ExportSpecifier],

	Kind:ImportOrExportKind,

	Surface:&mut Surface,
) {

	for Specifier in Each {
		let Name = Name(&Specifier.exported);

		match Kind == ImportOrExportKind::Type
			|| Specifier.export_kind == ImportOrExportKind::Type
		{
			true => {
				Surface.Types.insert(Name);
			},

			false => {
				Surface.Names.insert(Name);
			},
		}
	}
}

/// Infer the runtime export surface of one module.
///
/// # Errors
///
/// Returns the parser diagnostics when `<Text>` cannot be parsed.
pub fn Fn(Text:&str, FilePath:&str) -> Result<Surface, Vec<String>> {

	let Allocator = Allocator::default();

	let Return = Parser::new(
		&Allocator,

		Text,

		crate::Classify::SourceType::Fn(FilePath),
	)
	.parse();

	let Errors:Vec<String> = R!(Texted_List(Return.diagnostics));

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	let mut Surface = Surface::default();

	for Each in &Return.program.body {
		match Each {
			Statement::ExportDeclaration(Each) => {
				Declare(&Each.declaration, &mut Surface);
			},

			Statement::ExportNamedDeclaration(Each) => {
				Specifiers(&Each.specifiers, Each.export_kind, &mut Surface);
			},

			Statement::ExportFromDeclaration(Each) => {
				Specifiers(&Each.specifiers, Each.export_kind, &mut Surface);
			},

			Statement::ExportDefaultDeclaration(_) => {
				Surface.Default = true;
			},

			Statement::ExportAllDeclaration(_) => {
				Surface.Opaque = true;
			},

			_ => {},
		}
	}

	Ok(Surface)
}

/// The names a contract requires that a module does not establish.
///
/// An empty result is verification; it is not a claim that the two modules
/// behave alike. A gap whose resolution is `Unresolved` is a demand for the
/// re-export graph, not a refusal.
pub fn Verify(
	Each:&Type::Substitution,

	Original:&Surface,

	Provider:&Surface,
) -> Vec<Gap> {

	let mut Gaps:Vec<Gap> = Vec::new();

	for Binding in &Each.Exports {
		Match(Original, "Original", &Binding.Original, &mut Gaps);

		Match(Provider, "Provider", &Binding.Replacement, &mut Gaps);
	}

	// An `export *` never forwards `default`, so an open surface cannot make a
	// required default present. It is absent, not unresolved.
	match Each.IncludeDefault && !Provider.Default {
		true => {
			Gaps.push(Gap {
				Name:"default".to_string(),

				Resolution:Resolution::Absent,

				Side:"Provider",
			});
		},

		false => {},
	}

	Gaps
}

/// Record one name's resolution, when it is not present.
fn Match(Surface:&Surface, Side:&'static str, Name:&str, Gaps:&mut Vec<Gap>) {

	match Surface.Names.contains(Name) {
		true => {},

		false => {
			Gaps.push(Gap {
				Name:Name.to_string(),

				Resolution:match Surface.Opaque {
					true => Resolution::Unresolved,

					false => Resolution::Absent,
				},

				Side,
			});
		},
	}
}
