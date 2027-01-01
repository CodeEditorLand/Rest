//! # Classify::ModuleFormat: the module system a source actually uses
//!
//! ## Contract
//!
//! - `Fn(&Program) -> ModuleFormat::ConfigurationModuleFormat`: returns `EsModule` when the
//!   top-level statement list contains an import or export declaration,
//!   otherwise `CommonJS`.
//! - `MUST` decide from syntax only; `.js` names both systems.
//! - Refuses a dynamic import as a marker: `import()` is not a top-level
//!   declaration and leaves the result `CommonJS` (mechanism: statement match).
//!
//! ## Limits
//!
//! - It never returns `Amd`, `Umd` or `None`; those are caller instructions.
//! - It does not inspect the file extension or `require`/`module.exports`.

/// The module system the program's own syntax names: `EsModule` for any
/// top-level import or export declaration, `CommonJS` otherwise.
pub fn Fn(Program:&Program<'_>) -> ModuleFormat::ConfigurationModuleFormat {

	for Each in &Program.body {
		match Each {
			Statement::ImportDeclaration(_)

			| Statement::ExportAllDeclaration(_)

			| Statement::ExportFromDeclaration(_)

			| Statement::ExportNamedDeclaration(_)

			| Statement::ExportDefaultDeclaration(_) => {
				return ModuleFormat::ConfigurationModuleFormat::EsModule;
			},

			_ => {},
		}
	}

	ModuleFormat::ConfigurationModuleFormat::CommonJS
}

use Syntactic::TypeScript::Oxc::Ast::ast::{Program, Statement};

use crate::Configuration::ModuleFormat;
