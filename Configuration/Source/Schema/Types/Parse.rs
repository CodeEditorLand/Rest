//! # Schema::Types::Parse: typed declarations parsed from `vscode.d.ts`
//!
//! Parses `vscode.d.ts` declarations.

#[path = "Parse/Module_Body.rs"]
pub mod Module_Body;

#[path = "Parse/Namespace_Body.rs"]
pub mod Namespace_Body;

#[path = "Parse/Variables.rs"]
pub mod Variables;

#[path = "Parse/Is_Event.rs"]
pub mod Is_Event;

/// Parses exported declarations from `declare module 'vscode'`.
///
/// # Errors
///
/// Returns an `Err` naming the path on parse diagnostics or when no
/// `declare module 'vscode'` block is present.
pub fn Fn(
	Text: &str,

	Path: &Path,
) -> Result<crate::Schema::Types::SchemaTypes, String> {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Text,
		&Path.to_string_lossy(),
	);

	crate::Schema::Operation::Check_Diagnostics::Fn(&Parsed.diagnostics, Path)?;

	let mut Found = false;

	let mut Out = crate::Schema::Types::SchemaTypes::default();

	for Statement in &Parsed.program.body {
		if let Statement::TSExternalModuleDeclaration(Module) = Statement {
			if Module.id.value.as_str() != Some("vscode") {
				continue;
			}

			Found = true;

			if let Some(Body) = &Module.body {
				Module_Body(Body, Text, &mut Out);
			}
		}
	}

	if !Found {
		return Err(format!(
			"declare module 'vscode' not found in {}",
			Path.display()
		));
	}

	Ok(Out)
}

use std::path::Path;

use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::ast::{
		Declaration,
		Statement,
		TSModuleBlock,
		TSNamespaceDeclarationBody,
		TSType,
		VariableDeclaration,
		VariableDeclarationKind,
	},
};
use serde::{Deserialize, Serialize};

use crate::Schema::Types::Parse::Module_Body::Fn as Module_Body;
