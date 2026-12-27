//! # Configure::Terminal::Finder::ImplVisit: visit object properties
//!
//! ## Contract
//!
//! - `Visit::visit_object_property`: finds the `default` literal inside the
//!   property whose id matches and records its span.
//!
//! ## Limits
//!
//! - Only a static string-literal key and a static `default` identifier are
//!   recognised.

impl<'a> Visit<'a> for Finder<'_> {
	fn visit_object_property(&mut self, It:&ObjectProperty<'a>) {
		if !self.Inside {
			let Matches = match &It.key {
				PropertyKey::StaticStringLiteral(Each) => {
					Each.value.as_str() == Some(self.Property)
				},

				_ => false,
			};

			if Matches {
				self.Inside = true;

				walk::walk_object_property(self, It);

				self.Inside = false;

				return;
			}
		} else {
			let Named = match &It.key {
				PropertyKey::StaticIdentifier(Each) => {
					Each.name.as_str() == "default"
				},

				_ => false,
			};

			if Named {
				match &It.value {
					Expression::StringLiteral(Each) => {
						if Each.value.as_str() == Some(self.From) {
							self.Hit = Some((Each.span.start, Each.span.end));
						}
					},

					_ => {},
				}
			}
		}

		walk::walk_object_property(self, It);
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::{Expression, ObjectProperty, PropertyKey};
use Syntactic::TypeScript::Traverse::{Visit, walk};

use super::Struct as Finder;
