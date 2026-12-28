//! # Fact::Upstream::RouteShell::Argument::Routes: the route id array an argument holds
//!
//! ## Contract
//!
//! - `Fn(&Argument) -> Option<Vec<String>>`: the string elements of the array
//!   literal an argument is, in source order; `Some` with an empty list for an
//!   empty array.
//! - Refuses a non-array argument with `None` (mechanism: `match`), and skips a
//!   non-string element (mechanism: `continue`).
//!
//! ## Limits
//!
//! - Reads array literals only; a variable, call or spread argument answers
//!   `None`.
//! - Does not resolve constants inside the array.

/// The route id array a call argument holds.
pub fn Fn(Arg:&Argument<'_>) -> Option<Vec<String>> {

	let Argument::ArrayExpression(Array) = Arg else {
		return None;
	};

	let mut Out:Vec<String> = Vec::new();

	for Element in &Array.elements {
		let ArrayExpressionElement::StringLiteral(Lit) = Element else {
			continue;
		};

		let Some(Value) = Lit.value.as_str() else {
			continue;
		};

		Out.push(Value.to_string());
	}

	Some(Out)
}

use Syntactic::TypeScript::Oxc::Ast::ast::{Argument, ArrayExpressionElement};
