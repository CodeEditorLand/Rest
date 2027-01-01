//! # Define::Rule: one fold rule

/// One fold rule: an export of one module becomes a literal at every read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefineRuleRow {
	/// The module specifier the import names (`./platform.js` or its tail).
	pub Source: String,

	/// The exported name the import binds (`default` for the default import).
	pub Export: String,

	/// The member read to replace (`dataFolderName` on the default import), or
	/// empty for a bare identifier substitution.
	pub Member: String,

	/// The receiver expression text to match (`this.productService`), or empty
	/// for an import-bound read.
	pub Object: String,

	/// A bare ambient identifier (`__DEV__`), or empty for an import rule.
	/// Only a reference that resolves to no declared symbol is replaced, so a
	/// local of the same spelling stays as written.
	pub Global: String,

	/// The literal that replaces every read (`true`, `"macOS"`).
	pub Literal: String,
}
