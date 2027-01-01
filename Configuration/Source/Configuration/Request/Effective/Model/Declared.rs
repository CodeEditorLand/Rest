//! # Configuration::Request::Effective::Model::Declared: the upstream settings read
//!
//! ## Contract
//!
//! - `ModelDeclaredRow`: the upstream settings this module reads: `Target`,
//!   `Module`, `ModuleResolution`, `ExperimentalDecorators`,
//!   `UseDefineForClassFields`, `SourceMap`, `RemoveComments`, `JSX` and
//!   `ExtendsResolved`.
//! - `MUST NOT` guess a setting the document does not declare: each option is
//!   `None` when absent (mechanism: `Option` fields).
//!
//! ## Limits
//!
//! - Only the string and boolean options listed here are read.

/// The upstream settings this module reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelDeclaredRow {
	/// `compilerOptions.target`.
	pub Target: Option<String>,

	/// `compilerOptions.module`.
	pub Module: Option<String>,

	/// `compilerOptions.moduleResolution`.
	pub ModuleResolution: Option<String>,

	/// `compilerOptions.experimentalDecorators`, as written.
	pub ExperimentalDecorators: Option<bool>,

	/// `compilerOptions.useDefineForClassFields`.
	pub UseDefineForClassFields: Option<bool>,

	/// `compilerOptions.sourceMap`.
	pub SourceMap: Option<bool>,

	/// `compilerOptions.removeComments`.
	pub RemoveComments: Option<bool>,

	/// `compilerOptions.jsx`, as written (`react`, `react-jsx`, `preserve`,
	/// `react-native` or `react-jsxdev` enable JSX; `none` disables it).
	pub JSX: Option<String>,

	/// Whether the document's `extends` could be followed.
	pub ExtendsResolved: bool,
}
