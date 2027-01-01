//! # Configuration::Request::Profile: the compiler options one tree is compiled under
//!
//! ## Contract
//!
//! - `Fn(Root, SourceMaps, Minify, StripComments) -> Struct`: reads the pinned
//!   tsconfig the tree carries (`Effective::Fn`), inherits its values
//!   (`Compiler::RequestCompilerRow::From`, or
//!   `Compiler::RequestCompilerRow::default()` when none is declared), and
//!   applies the explicit gates: `Config.SourceMap` to `SourceMaps`,
//!   `Config.Minify` to `Minify`, and `Config.Comments` off when
//!   `StripComments` is set.
//! - `Line(&Struct) -> String`: renders the `profile` receipt line - target and
//!   module with their origin, module format, and sourceMap and comments beside
//!   the declared value (or `undeclared`).
//! - `MUST` apply `SourceMaps` after the inheritance (mechanism: assignment in
//!   `Fn`).
//! - `MUST NOT` dress a default as a declaration: an undeclared setting prints
//!   `undeclared` (mechanism: `match` on `Option`).
//!
//! ## Limits
//!
//! - `Root` is a string path; a tree with no readable `src/tsconfig.base.json`
//!   gets the standalone default and `Declared: None`.
//! - `Line` renders text; it does not validate the settings.
//!
//! Because: one owner for the resolution means a second consumer cannot
//! resolve the options differently.

pub mod Fn;

pub mod Line;

/// The compiler options for one tree, with the declaration they came from.
pub struct RequestProfile {
	/// The tree the profile was resolved for.
	pub Root: String,

	/// The options in force.
	pub Config: Configuration::Request::Compiler::RequestCompilerRow,

	/// The pinned declaration the tree carries, when it has one.
	pub Declared: Option<
		Configuration::Request::Effective::Model::Declared::ModelDeclaredRow,
	>,
}

use crate::Configuration;
