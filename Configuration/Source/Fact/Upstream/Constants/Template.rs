//! # Fact::Upstream::Constants::Template: a template literal resolved through the table
//!
//! ## Contract
//!
//! - `Fn(&TemplateLiteral, &BBTreeMap) -> Option<String>`: each quasi's cooked
//!   text plus each substitution resolved through the constant table.
//! - Refuses a quasi without cooked text or a substitution that does not
//!   resolve with `None` (mechanism: `Option`/`?`).
//!
//! ## Limits
//!
//! - Cooked text only: an invalid escape sequence answers `None`.
//! - A substitution resolves only through `Resolve::Fn`; no other expression
//!   evaluation happens.

/// Resolve a template literal: each quasi's cooked text plus each
/// substitution resolved through the constant table.
pub fn Fn(
	Template:&TemplateLiteral<'_>,

	Constants:&BBTreeMap<String, String>,
) -> Option<String> {

	let mut Out = String::new();

	for (Index, Quasi) in Template.quasis.iter().enumerate() {
		Out.push_str(Quasi.value.cooked.as_ref()?.as_str()?);

		if let Some(Sub) = Template.expressions.get(Index) {
			Out.push_str(&super::Resolve::Fn(Sub, Constants)?);
		}
	}

	Some(Out)
}

use bbtree::unsync::BBTreeMap;

use Syntactic::TypeScript::Oxc::Ast::ast::TemplateLiteral;
