//! # Classify::ModuleFormat: the module system a source actually uses
//!
//! ## What this is
//!
//! Reads a parsed program and answers whether it is an ECMAScript module or a
//! CommonJS module - from the syntax the file contains, not from its extension
//! and not from a flag.
//!
//! ## Why it exists
//!
//! The format was declared, never detected. `--Module` parses into
//! `Configuration::ModuleFormat::Enum`, whose default is `CommonJS`, and that
//! value becomes a string on the transform config for every file in the tree.
//! VS Code's tree is ECMAScript modules: its `.js` files say `import` and
//! `export`. A default that says otherwise is a claim about the source made
//! before the source is read.
//!
//! Detection is cheap here because the file is already parsed: the module
//! syntax is in the top-level statement list, and asking it cannot disagree
//! with what the generator is about to emit.
//!
//! ## What it refuses
//!
//! - A guess from the extension: `.js` names both systems. Only the syntax
//!   decides.
//! - A dynamic import as a marker: `import()` is legal in a script, so a file
//!   whose only import is dynamic is CommonJS.
//! - The declared formats: `Amd`, `Umd` and `None` are instructions a caller can
//!   give, never answers this reads from a program.

use oxc_ast::ast::{Program, Statement};

use crate::Configuration::ModuleFormat;

/// The module system the program's own syntax names.
pub fn Fn(Program:&Program<'_>) -> ModuleFormat::Enum {
	for Each in &Program.body {
		match Each {
			Statement::ImportDeclaration(_)
			| Statement::ExportAllDeclaration(_)
			| Statement::ExportFromDeclaration(_)
			| Statement::ExportNamedDeclaration(_)
			| Statement::ExportDefaultDeclaration(_) => {
				return ModuleFormat::Enum::EsModule;
			},

			_ => {},
		}
	}

	ModuleFormat::Enum::CommonJS
}
