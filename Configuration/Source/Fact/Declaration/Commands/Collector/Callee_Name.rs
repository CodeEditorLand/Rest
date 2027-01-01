//! # Fact::Declaration::Commands::Collector::Callee_Name: the called name
//!
//! ## Contract
//!
//! - `Fn(&Expression) -> Option<String>`: the callee name when the callee is an
//!   identifier or a static member property.
//!
//! ## Limits
//!
//! - Only an identifier or a static member property is recognised.

/// The callee name when the callee is an identifier or a static member
/// property.
pub(super) fn Fn(Callee: &Expression<'_>) -> Option<String> {
	match Callee {
		Expression::Identifier(One) => Some(One.name.as_str().to_string()),

		Expression::StaticMemberExpression(One) => {
			Some(One.property.name.as_str().to_string())
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;
