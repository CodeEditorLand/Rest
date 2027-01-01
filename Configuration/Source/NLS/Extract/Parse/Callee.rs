//! # NLS::Extract::Parse::Callee: the called name of a localization call
//!
//! ## Contract
//!
//! - `Fn(&Expression) -> Option<String>`: the called name, when it is
//!   `localize`, `localize2` or `nls.<those>`.
//!
//! ## Limits
//!
//! - Only a bare identifier or a member on the `nls` identifier is recognised.

/// The called name, when it is `localize`, `localize2` or `nls.<those>`.
pub(crate) fn Fn(Callee: &Expression) -> Option<String> {
	match Callee {
		Expression::Identifier(Each) => Some(Each.name.as_str().to_string()),

		// `nls.localize(...)`: only the receiver named `nls` counts, so an
		// unrelated object that happens to have a `localize` method is not
		// mistaken for the localization API.
		Expression::StaticMemberExpression(Each) => {
			let Object = match &Each.object {
				Expression::Identifier(Each) => Each.name.as_str(),

				_ => return None,
			};

			match Object == "nls" {
				true => Some(Each.property.name.as_str().to_string()),

				false => None,
			}
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;
