//! # Substitute::Infer: the exports a module actually has
//!
//! ## What this is
//!
//! Parses one module with OXC and records the names it exports at run time:
//! declarations, specifier lists, re-exports, whether it forwards `default`,
//! and whether an `export *` makes the surface open. Type-only exports are
//! recorded separately, because a type cannot be forwarded by a value
//! re-export.
//!
//! ## Why it exists
//!
//! A substitution names an original export and a provider export. Output
//! declared those names by hand, so a provider that renamed or dropped a
//! symbol produced a re-export that resolves to `undefined` at run time and
//! compiles cleanly. The names are already in the source; the contract should
//! be checked against the module, not trusted.
//!
//! This is compiler-local analysis, not architectural derivation: it reads the
//! two modules the contract already names and answers one question about them.
//!
//! ## What it refuses
//!
//! - A parse with errors: the diagnostics are returned, never a partial
//!   surface.
//! - A type export counted as a value: `export type { X }` is recorded in
//!   `Types`, and a value binding naming it is missing.
//! - A claim about an open surface: with `export *` the name cannot be refuted,
//!   so the gap is `Unresolved` rather than absent - and an open surface still
//!   does not forward `default`, which stays `Absent`.
//!
//! Implementation detail: `Fn` reads the top-level statement list only.
//! Conditional exports and `module.exports` are not visible to it, and a
//! module using them reports `Opaque` only when it says so with `export *`.

use std::collections::BTreeSet;

use oxc_allocator::Allocator;
use oxc_ast::ast::{
	Declaration,
	ImportOrExportKind,
	ModuleExportName,
	Statement,
};
use oxc_parser::Parser;
use oxc_span::SourceType;

use super::Type;

/// The runtime export surface of one module.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Surface {
	/// Names exported as values.
	pub Names:BTreeSet<String>,

	/// Names exported as types only.
	pub Types:BTreeSet<String>,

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

/// The source type the file's extension names.
fn Kind(FilePath:&str) -> SourceType {
	let Extension = std::path::Path::new(FilePath)
		.extension()
		.and_then(|Each| Each.to_str())
		.unwrap_or("");

	match Extension {
		"ts" | "mts" => SourceType::ts(),

		"tsx" => SourceType::tsx(),

		"mjs" => SourceType::mjs(),

		"cjs" => SourceType::cjs(),

		"js" | "jsx" => SourceType::unambiguous(),

		_ => SourceType::unambiguous(),
	}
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
pub fn Fn(Text:&str, FilePath:&str) -> Result<Surface, Vec<String>> {
	let Allocator = Allocator::default();

	let Return = Parser::new(&Allocator, Text, Kind(FilePath)).parse();

	let Errors:Vec<String> =
		Return.diagnostics.iter().map(|Each| Each.to_string()).collect();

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
				Side:"Provider",

				Name:"default".to_string(),

				Resolution:Resolution::Absent,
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
				Side,

				Name:Name.to_string(),

				Resolution:match Surface.Opaque {
					true => Resolution::Unresolved,

					false => Resolution::Absent,
				},
			});
		},
	}
}
