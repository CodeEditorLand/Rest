//! # Schema::Model: the schema model, parsing and API surface
//!
//! Router for the schema model, operation, build, collect, parse and API
//! children; each child owns its contract.

#[path = "Shape.rs"]
pub mod Shape;

#[path = "Operation.rs"]
pub mod Operation;

#[path = "Build.rs"]
pub mod Build;

#[path = "Collect.rs"]
pub mod Collect;

/// Parses the VS Code sources into the typed schema model.
#[path = "Parse.rs"]
pub mod Parse;

/// Exported `vscode.d.ts` API function parsing.
#[path = "API.rs"]
pub mod API;
