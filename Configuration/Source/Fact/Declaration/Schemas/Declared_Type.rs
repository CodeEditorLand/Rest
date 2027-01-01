//! # Fact::Declaration::Schemas::Declared_Type: one declared `vscode.d.ts` schema row
//!
//! ## Contract
//!
//! - `Fn(<Kind>, <Name>) -> Store::Contract::Schema::Type`: builds one declared
//!   `vscode.d.ts` schema row with ID `vscode.d.ts#<Name>`, module
//!   `vscode.d.ts`, side `unknown` and derivation `oxc:vscode-types-declared`.
//!
//! ## Limits
//!
//! - It carries names only: no line, members, heritage or holes.

/// Build one declared `vscode.d.ts` schema row.
pub(super) fn Fn(Kind: &str, Name: &str) -> Store::Contract::Schema::Type {
	Store::Contract::Schema::Type {
		Derivation: String::from("oxc:vscode-types-declared"),

		Extends: Vec::new(),

		Holes: Vec::new(),

		ID: format!("vscode.d.ts#{Name}"),

		Kind: Kind.to_string(),

		Line: None,

		Members: Vec::new(),

		Module: String::from("vscode.d.ts"),

		Name: Name.to_string(),

		Side: String::from("unknown"),

		SourceSHA256: None,
	}
}
