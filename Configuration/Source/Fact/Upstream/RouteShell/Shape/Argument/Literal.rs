//! # Fact::Upstream::RouteShell::Argument::Literal: the string literal an argument holds
//!
//! ## Contract
//!
//! - `Fn(&Argument) -> Option<String>`: the string literal an argument is, when
//!   it is one.
//! - Refuses any other argument kind with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Reads string literals only; an identifier, template or member argument
//!   answers `None`.

/// The string a call argument holds.
pub fn Fn(Arg:&Argument<'_>) -> Option<String> {

	match Arg {
		Argument::StringLiteral(Lit) => Lit.value.as_str().map(str::to_string),

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::Argument;
