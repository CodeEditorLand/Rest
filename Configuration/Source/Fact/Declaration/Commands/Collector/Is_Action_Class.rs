//! # Fact::Declaration::Commands::Collector::Is_Action_Class: whether a class is an action
//!
//! ## Contract
//!
//! - `Fn(&Class) -> bool`: whether the class heritage names `Action2` or a name
//!   ending in `Action` (`EditorAction`, `Action`, ...).
//!
//! ## Limits
//!
//! - Only an identifier or a static member property heritage is recognised.

/// Whether the class heritage names an action base.
pub(super) fn Fn(It: &Class<'_>) -> bool {
	let Name = match It.heritage.as_ref() {
		Some(Heritage) => {
			match &Heritage.expression {
				Expression::Identifier(One) => One.name.as_str(),

				Expression::StaticMemberExpression(One) => {
					One.property.name.as_str()
				},

				_ => return false,
			}
		},

		None => return false,
	};

	Name == "Action2" || Name.ends_with("Action")
}

use Syntactic::TypeScript::Oxc::Ast::ast::{Class, Expression};
