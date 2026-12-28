//! # Prerequisite::ExtensionPoint::Index::Literal: the descriptor's extension point
//!
//! ## Contract
//!
//! - `Fn(<Object>) -> Option<String>`: the `extensionPoint` a descriptor object
//!   literal names, when it names one with a string literal.
//!
//! ## Limits
//!
//! - A key that is not valid UTF-8 cannot name an extension point.

/// The `extensionPoint` a descriptor object literal names, when it does.
pub(crate) fn Fn(Object:&ast::ObjectExpression<'_>) -> Option<String> {

	for Each in &Object.properties {
		let Property = match Each {
			ast::ObjectPropertyKind::ObjectProperty(Value) => Value,

			_ => continue,
		};

		// 0.162 made the two key arms different types - an identifier name is
		// `&str`, a string literal's value is a fallible `JSStr` - so both are
		// normalised to `String` before comparing.

		if (match &Property.key {
			ast::PropertyKey::StaticIdentifier(Ident) => Ident.name.to_string(),

			ast::PropertyKey::StringLiteral(Text) => {
				match Text.value.as_str() {
					Some(Each) => Each.to_string(),

					// A key that is not valid UTF-8 cannot name an
					// extension point.
					None => continue,
				}
			},

			_ => continue,
		}) != PropertyName::Const
		{
			continue;
		}

		match &Property.value {
			ast::Expression::StringLiteral(Text) => {
				return Text.value.as_str().map(|Each| Each.to_string());
			},

			_ => {},
		}
	}

	None
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use super::super::Contract::PropertyName;
