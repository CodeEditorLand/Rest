//! # Fact::Declaration::Schemas::Collector::Base: build a schema row with defaults
//!
//! ## Contract
//!
//! - `Base(&mut self, <Kind>, <Name>, <Span>) ->
//!   Store::Contract::Schema::Type`: builds a schema row with the common
//!   defaults and the line of the span start.
//!
//! ## Limits
//!
//! - `ID`, `Module` and `Side` are left empty; `Extends`, `Holes` and `Members`
//!   start empty.

impl<'a> SchemasCollectorRow<'a> {
	/// Build a schema row with the common defaults.
	pub(crate) fn Base(
		&mut self,

		Kind: &str,

		Name: String,

		Span: Syntactic::TypeScript::Oxc::Span,
	) -> Store::Contract::Schema::Type {
		Store::Contract::Schema::Type {
			Derivation: String::from("oxc:declaration"),

			Extends: Vec::new(),

			Holes: Vec::new(),

			ID: String::new(),

			Kind: Kind.to_string(),

			Line: Some(self.Line(Span.start)),

			Members: Vec::new(),

			Module: String::new(),

			Name,

			Side: String::new(),

			SourceSHA256: None,
		}
	}
}

use super::super::SchemasCollectorRow;
