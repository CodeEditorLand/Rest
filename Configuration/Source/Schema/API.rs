//! # Schema::API: exported `vscode.d.ts` API functions
//!
//! ## Contract
//!
//! - Declares the API parsing children (`Add`, `Module`, `Namespace`,
//!   `Namespace_Body`, `Params`, `Parse`, `Pattern_Name`).
//! - `SchemaAPI`: one exported VS Code API function with `Namespace`, `Name`,
//!   `Params` in source order (including a trailing rest parameter) and
//!   `Returns` as the exact return type text from the AST.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the parse
//!   refusals.
//!
//! Schema index: this file declares its children and owns `SchemaAPI`.

/// Add one exported function declaration as an API entry.
#[path = "API/Add.rs"]
pub mod Add;

/// Walk a module block for exported namespaces.
#[path = "API/Module.rs"]
pub mod Module;

/// Read one namespace declaration.
#[path = "API/Namespace.rs"]
pub mod Namespace;

/// Walk a namespace body for exported functions.
#[path = "API/Namespace_Body.rs"]
pub mod Namespace_Body;

/// Read API function parameters.
#[path = "API/Params.rs"]
pub mod Params;

/// Parse `vscode.d.ts` API functions.
#[path = "API/Parse.rs"]
pub mod Parse;

/// Read an exact binding pattern name.
#[path = "API/Pattern_Name.rs"]
pub mod Pattern_Name;

/// One exported VS Code API function from `vscode.d.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchemaAPI {
	/// Exact namespace name (`window`, `workspace`, `commands`, ...).
	pub Namespace: String,

	/// Exact function name (`showInformationMessage`, `openTextDocument`,
	/// ...).
	pub Name: String,

	/// Parameters in source order, including a trailing rest parameter.
	pub Params: Vec<crate::Schema::Shape::API_Param::ShapeAPI_Param>,

	/// Exact return type text from the AST (`Thenable<T | undefined>`).
	pub Returns: String,
}

use serde::{Deserialize, Serialize};
