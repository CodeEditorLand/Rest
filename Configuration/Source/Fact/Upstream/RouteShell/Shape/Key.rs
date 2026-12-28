//! # Fact::Upstream::RouteShell::Key: the property key name, bare or quoted
//!
//! ## Contract
//!
//! - `Fn(&PropertyKey) -> Option<String>`: the name of a static identifier key
//!   (`Browser`) or a static string literal key (`"Bundled/Browser"`).
//! - Refuses a computed or non-static key with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Recognises static identifier and static string literal keys only; a
//!   computed key answers `None`.

/// The property key name, bare (`Browser`) or quoted (`"Bundled/Browser"`).
pub fn Fn(Key:&PropertyKey<'_>) -> Option<String> {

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

use Syntactic::TypeScript::Oxc::Ast::ast::PropertyKey;
