//! # Prerequisite::ExtensionPoint::Visit::Collector::Descriptor: record a parameter descriptor
//!
//! ## Contract
//!
//! - `Descriptor(&mut self, <Object>)`: records a descriptor whose
//!   `extensionPoint` is a parameter reference as pending; an unresolved one
//!   increments `Unresolved`.
//!
//! ## Limits
//!
//! - Only an identifier property value is resolved as a parameter; any other
//!   value is unresolved.

impl VisitCollectorRow {
	/// Record a descriptor whose `extensionPoint` is a parameter reference.
	pub(crate) fn Descriptor(&mut self, Object: &ast::ObjectExpression<'_>) {
		for Each in &Object.properties {
			let Property = match Each {
				ast::ObjectPropertyKind::ObjectProperty(Value) => Value,

				_ => continue,
			};

			if (match &Property.key {
				ast::PropertyKey::StaticIdentifier(Ident) => {
					Ident.name.to_string()
				},

				ast::PropertyKey::StringLiteral(Text) => {
					match Text.value.as_str() {
						Some(Each) => Each.to_string(),

						None => continue,
					}
				},

				_ => continue,
			}) != PropertyName::Const
			{
				continue;
			}

			match &Property.value {
				ast::Expression::Identifier(Ident) => {
					match self.Parameter(&Ident.name) {
						Some(Each) => {
							self.Pending.push(Each);

							return;
						},

						None => {},
					}
				},

				_ => {},
			}

			self.Unresolved += 1;

			return;
		}
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use super::{super::super::Contract::PropertyName, VisitCollectorRow};
