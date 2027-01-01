//! # Fact::Declaration::Commands::Collector::Is_Alias: whether a callee is an alias registration
//!
//! ## Contract
//!
//! - `Is_Alias(&self, <Callee>) -> bool`: whether a callee is
//!   `registerCommandAlias` (bare or via a registry member).
//!
//! ## Limits
//!
//! - Only an identifier or a static member property is recognised.

impl<'a, 'e> CommandsCollectorRow<'a, 'e> {

	/// Whether a callee is `registerCommandAlias`.
	pub(super) fn Is_Alias(&self, Callee:&Expression<'a>) -> bool {
		match Callee {
			Expression::Identifier(One) => One.name == "registerCommandAlias",

			Expression::StaticMemberExpression(One) => {
				One.property.name == "registerCommandAlias"
			},

			_ => false,
		}
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Expression;

use super::CommandsCollectorRow;
