//! # Schema::API::Parse: parse `vscode.d.ts` API functions
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Path>) -> Result<Vec<Struct>, String>`: parses `Text` as
//!   TypeScript with OXC, collects exported functions inside `declare module
//!   'vscode'` namespaces into `API::Struct` entries, and returns them sorted
//!   by `(Namespace, Name)` with overloads in source order.
//! - Refuses parse diagnostics (mechanism: `Result` naming the file and every
//!   diagnostic).
//! - Refuses a missing `declare module 'vscode'` block (mechanism: `Result`
//!   naming the path).
//!
//! ## Limits
//!
//! - Other module blocks are ignored.
//! - Function declarations only: exported variables, classes and interfaces are
//!   not API entries.

/// Parses exported functions from `declare module 'vscode'`.
///
/// # Errors
///
/// Returns an `Err` naming the path on parse diagnostics or when no
/// `declare module 'vscode'` block is present.
pub fn Fn(Text:&str, Path:&Path) -> Result<Vec<Struct>, String> {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Text,
		&Path.to_string_lossy(),
	);

	crate::Schema::Operation::Check_Diagnostics::Fn(&Parsed.diagnostics, Path)?;

	let mut Found = false;

	let mut Out:Vec<Struct> = Vec::new();

	for Statement in &Parsed.program.body {
		if let Statement::TSExternalModuleDeclaration(Module) = Statement {
			if Module.id.value.as_str() != Some("vscode") {
				continue;
			}

			Found = true;

			if let Some(Body) = &Module.body {
				crate::Schema::API::Module::Fn(Body, Text, &mut Out);
			}
		}
	}

	if !Found {
		return Err(format!(
			"declare module 'vscode' not found in {}",
			Path.display()
		));
	}

	Out.sort_by(|Left, Right| {
		Left.Namespace
			.cmp(&Right.Namespace)
			.then_with(|| Left.Name.cmp(&Right.Name))
	});

	Ok(Out)
}

use std::path::Path;

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{Declaration, Statement};

use crate::Schema::API::Struct;
