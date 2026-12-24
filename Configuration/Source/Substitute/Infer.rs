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
use oxc_ast::ast::Declaration;
use oxc_ast::ast::ImportOrExportKind;
use oxc_ast::ast::ModuleExportName;
use oxc_ast::ast::Statement;

use crate::Substitute::Type;
use crate::Substitute::Infer::Surface::Struct as Surface;
use crate::Substitute::Infer::Declare::Fn as Declare;
use crate::Substitute::Infer::Specifiers::Fn as Specifiers;

pub mod Surface;

pub mod Resolution;

pub mod Gap;

pub mod Name;

pub mod Declare;

pub mod Specifiers;

pub mod Verify;

pub mod Match;


/// Infer the runtime export surface of one module.
///
/// # Errors
///
/// Returns the parser diagnostics when `<Text>` cannot be parsed.
pub fn Fn(Text:&str, FilePath:&str) -> Result<Surface, Vec<String>> {
	let Allocator = Allocator::default();

	let Return = Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, FilePath);

	let Errors:Vec<String> = Syntactic::TypeScript::Parse::Diagnostics::Fn(&Return);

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
