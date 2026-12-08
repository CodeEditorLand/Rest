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
//! - A claim about an open surface: with `export *`, absence is not proof, so
//!   `Opaque` is set and `Verify` treats the module as unable to refute a name.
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

/// One name a contract requires and a module does not export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Missing {
	/// `Original` or `Provider`.
	pub Side:&'static str,

	/// The export name that is absent.
	pub Name:String,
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

/// The names a contract requires and a module does not export.
///
/// An empty result is verification; it is not a claim that the two modules
/// behave alike.
pub fn Verify(
	Each:&Type::Substitution,

	Original:&Surface,

	Provider:&Surface,
) -> Vec<Missing> {
	let mut Missing:Vec<Missing> = Vec::new();

	for Binding in &Each.Exports {
		match Original.Opaque || Original.Names.contains(&Binding.Original) {
			true => {},

			false => {
				Missing.push(Missing {
					Side:"Original",

					Name:Binding.Original.clone(),
				});
			},
		}

		match Provider.Opaque || Provider.Names.contains(&Binding.Replacement) {
			true => {},

			false => {
				Missing.push(Missing {
					Side:"Provider",

					Name:Binding.Replacement.clone(),
				});
			},
		}
	}

	match Each.IncludeDefault && !Provider.Default && !Provider.Opaque {
		true => {
			Missing.push(Missing {
				Side:"Provider",

				Name:"default".to_string(),
			});
		},

		false => {},
	}

	Missing
}
