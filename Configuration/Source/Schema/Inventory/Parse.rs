//! # Schema::Inventory::Parse: declaration and protocol inventory AST parsers
//!
//! AST parsers for the declaration and protocol inventories.

#[path = "Parse/Protocol.rs"]
pub mod Protocol;

#[path = "Parse/Dts_Body.rs"]
pub mod Dts_Body;

#[path = "Parse/Namespace_Members.rs"]
pub mod Namespace_Members;

#[path = "Parse/Decl_Name.rs"]
pub mod Decl_Name;

#[path = "Parse/Decl_Kind.rs"]
pub mod Decl_Kind;

#[path = "Parse/Leading_Doc.rs"]
pub mod Leading_Doc;

#[path = "Parse/Proxy_Collector.rs"]
pub mod Proxy_Collector;

/// Parses the `declare module 'vscode'` declarations from `Text`.
///
/// # Errors
///
/// Returns an `Err` naming the path and every parse diagnostic.
pub fn Fn(
	Text: &str,

	Path: &Path,
) -> Result<crate::Schema::Inventory::Dts::InventoryDts, String> {
	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Text,
		&Path.to_string_lossy(),
	);

	crate::Schema::Operation::Check_Diagnostics::Fn(&Parsed.diagnostics, Path)?;

	let mut Out = crate::Schema::Inventory::Dts::InventoryDts::default();

	for Statement in &Parsed.program.body {
		if let Statement::TSExternalModuleDeclaration(Module) = Statement {
			if Module.id.value.as_str() != Some("vscode") {
				continue;
			}

			if let Some(Body) = &Module.body {
				Dts_Body(Body, Text, &mut Out);
			}
		}
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::ast::{
			BindingPattern,
			CallExpression,
			Declaration,
			Expression,
			Statement,
			TSModuleBlock,
			TSNamespaceDeclaration,
			TSNamespaceDeclarationBody,
			TSSignature,
			VariableDeclarationKind,
		},
	},
	Traverse::{Visit, walk},
};
use serde::{Deserialize, Serialize};

use crate::Schema::{
	Collect::Key_Name::Fn as Key_Name,
	Inventory::Parse::Dts_Body::Fn as Dts_Body,
};
