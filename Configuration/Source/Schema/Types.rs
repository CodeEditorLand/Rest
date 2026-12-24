//! # Schema::Types: `vscode.d.ts` declaration inventory
//!
//! ## Contract
//!
//! - `Parse::Fn(<Text>, <Path>) -> Result<Types, String>`: parses `vscode.d.ts`
//!   with Rest/OXC and collects the exact exported top-level interfaces,
//!   classes, enums, type aliases, namespaces, `const` variables and functions
//!   from the `declare module 'vscode'` block.
//! - `MUST` record `Events` as the subset of `Variables` whose type references
//!   `Event`; `Variables` keeps every `const` declaration in source order.
//! - `MUST` walk both exported and bare top-level namespaces for their exported
//!   variables and functions; only exported namespaces are listed in
//!   `Namespaces`.
//! - Refuses parse diagnostics (mechanism: `Result` naming the file and every
//!   diagnostic).
//! - Refuses a missing `declare module 'vscode'` block (mechanism: `Result`
//!   naming the path).
//!
//! ## Limits
//!
//! - Other module blocks are ignored.
//! - Top-level interfaces, classes, enums and type aliases are exported
//!   declarations only; nested namespace declarations are not descended.
//! - Only `const` variable declarations are recorded; `let` and `var` are
//!   skipped.
//! - Function overloads stay separate entries in source order; names only, no
//!   parameter or return details.

/// Parses `vscode.d.ts` declarations.
#[path = "Types/Parse.rs"]
pub mod Parse;


/// Declaration names parsed from `vscode.d.ts`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Exported top-level interface names, in source order.
	#[serde(default)]
	pub Interfaces:Vec<String>,

	/// Exported top-level class names, in source order.
	#[serde(default)]
	pub Classes:Vec<String>,

	/// Exported top-level enum names, in source order.
	#[serde(default)]
	pub Enums:Vec<String>,

	/// Exported top-level type alias names, in source order.
	#[serde(default)]
	pub Aliases:Vec<String>,

	/// `const` variables whose type references `Event`, in source order.
	#[serde(default)]
	pub Events:Vec<String>,

	/// Exported top-level namespace names, in source order.
	#[serde(default)]
	pub Namespaces:Vec<String>,

	/// Exported `const` variable names from the module and its namespaces, in
	/// source order.
	#[serde(default)]
	pub Variables:Vec<String>,

	/// Exported function names from the module and its namespaces, in source
	/// order (overloads stay separate).
	#[serde(default)]
	pub Functions:Vec<String>,
}

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSModuleBlock;
use oxc_ast::ast::TSNamespaceDeclarationBody;
use oxc_ast::ast::TSType;
use oxc_ast::ast::VariableDeclaration;
use oxc_ast::ast::VariableDeclarationKind;
use serde::Deserialize;
use serde::Serialize;
