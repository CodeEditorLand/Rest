//! # Fact::Declaration::Commands::Collector::Object_ID: the `id` of an object literal
//!
//! ## Contract
//!
//! - `Resolve_Object_ID(&self, &ObjectExpression) -> Option<String>`: the
//!   resolved value of the first static `id` property.
//! - `Has_Property(&ObjectExpression, &str) -> bool`: whether a static property
//!   with the given name exists.
//! - `Key_Name(&PropertyKey) -> Option<String>`: the static property name.
//!
//! ## Limits
//!
//! - Only a static identifier or static string-literal key is recognised.
//! - The first matching property wins.

impl<'a, 'e> CommandsCollectorRow<'a, 'e> {
	/// The resolved value of the first static `id` property.
	pub(super) fn Resolve_Object_ID(
		&self,

		Object: &ObjectExpression<'_>,
	) -> Option<String> {
		for One in &Object.properties {
			let ObjectPropertyKind::ObjectProperty(Prop) = One else {
				continue;
			};

			if let Some(Key) = Self::Key_Name(&Prop.key) {
				if Key == "id" {
					return self.Resolve_Expression(&Prop.value);
				}
			}
		}

		None
	}

	/// Whether the object has a static property with the given name.
	pub(super) fn Has_Property(
		Object: &ObjectExpression<'_>,

		Wanted: &str,
	) -> bool {
		for One in &Object.properties {
			let ObjectPropertyKind::ObjectProperty(Prop) = One else {
				continue;
			};

			if let Some(Key) = Self::Key_Name(&Prop.key) {
				if Key == Wanted {
					return true;
				}
			}
		}

		false
	}

	/// The static property name when the key is an identifier or string
	/// literal.
	pub(super) fn Key_Name(Key: &PropertyKey<'_>) -> Option<String> {
		match Key {
			PropertyKey::StaticIdentifier(One) => {
				Some(One.name.as_str().to_string())
			},

			PropertyKey::StaticStringLiteral(One) => {
				One.value.as_str().map(str::to_string)
			},

			_ => None,
		}
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	ObjectExpression,
	ObjectPropertyKind,
	PropertyKey,
};

use super::CommandsCollectorRow;
