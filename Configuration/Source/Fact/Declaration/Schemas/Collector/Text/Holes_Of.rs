//! # Fact::Declaration::Schemas::Collector::Holes_Of: holes for an unresolved type text
//!
//! ## Contract
//!
//! - `Holes_Of(&self, <Text>) ->
//!   Vec<Store::Contract::Schema::Hole::SchemaHole>`: one `Type` hole when the
//!   text contains `extends `, `infer `, `keyof `, `typeof `, `: any` or `
//!   any,`; otherwise none.
//!
//! ## Limits
//!
//! - It records a hole instead of resolving the type.

impl<'a> SchemasCollectorRow<'a> {
	/// Holes for a type text that cannot be resolved to a concrete type.
	pub(crate) fn Holes_Of(
		&self,

		Text: &str,
	) -> Vec<Store::Contract::Schema::Hole::SchemaHole> {
		if (Text.contains("extends ")
			|| Text.contains("infer ")
			|| Text.contains("keyof ")
			|| Text.contains("typeof "))
			|| (Text.contains(": any") || Text.contains(" any,"))
		{
			vec![Store::Contract::Schema::Hole::SchemaHole {
				Expected: String::from("Type"),

				Text: Text.to_string(),
			}]
		} else {
			Vec::new()
		}
	}
}

use super::super::SchemasCollectorRow;
