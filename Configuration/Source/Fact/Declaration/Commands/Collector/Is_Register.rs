//! # Fact::Declaration::Commands::Collector::Is_Register: whether a callee registers a command
//!
//! ## Contract
//!
//! - `Is_Register(&self, <Callee>) -> bool`: whether a callee is
//!   `registerCommand` or `registerCommandAlias` (bare or via a registry
//!   member).
//!
//! ## Limits
//!
//! - Only an identifier or a static member property is recognised.

impl<'a, 'e> CommandsCollectorRow<'a, 'e> {
	/// Whether a callee is `registerCommand` or `registerCommandAlias` (bare or
	/// via a registry member).
	pub(super) fn Is_Register(&self, Callee: &Expression<'a>) -> bool {
		match Callee {
			Expression::Identifier(One) => {
				One.name == "registerCommand"
					|| One.name == "registerCommandAlias"
			},

			Expression::StaticMemberExpression(One) => {
				One.property.name == "registerCommand"
					|| One.property.name == "registerCommandAlias"
			},

			_ => false,
		}
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;

use super::CommandsCollectorRow;
