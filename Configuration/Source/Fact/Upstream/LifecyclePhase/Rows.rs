//! # Fact::Upstream::LifecyclePhase::Rows: one enum body as name/value/origin rows
//!
//! ## Contract
//!
//! - `Fn(&TSEnumDeclaration<'_>) -> Vec<Row>`: one row per enum member with
//!   a non-negative integer literal initializer, in declaration order: `Name`,
//!   `Value` and `Origin` (`<Pointer>#LifecyclePhase.<Name>`, the declaring file
//!   plus the member identity).
//! - `MUST` carry the symbol origin of every row (mechanism: the parsed member
//!   name plus `Pointer`).
//! - Refuses a member without a numeric initializer, or with a negative,
//!   fractional or out-of-range value, by skipping it (mechanism: `continue`).
//!
//! ## Limits
//!
//! - Reads numeric literals only; a computed or string-valued member is
//!   skipped.
//! - A string member name is kept as written; an escaped value is not decoded.

/// Build the rows of one enum body in declaration order.
pub fn Fn(
	Decl: &TSEnumDeclaration<'_>,
) -> Vec<Common::LifecyclePhase::Row::Row> {
	let mut Out: Vec<Common::LifecyclePhase::Row::Row> = Vec::new();

	for Member in &Decl.body.members {
		let Name = match &Member.id {
			TSEnumMemberName::Identifier(Ident) => {
				Ident.name.as_str().to_string()
			},

			TSEnumMemberName::String(Lit) => {
				match Lit.value.as_str() {
					Some(Value) => Value.to_string(),

					None => continue,
				}
			},

			_ => continue,
		};

		let Some(Expression::NumericLiteral(Lit)) = &Member.initializer else {
			continue;
		};

		if Lit.value < 0.0
			|| Lit.value.fract() != 0.0
			|| Lit.value > u32::MAX as f64
		{
			continue;
		}

		let Origin =
			format!("{}#LifecyclePhase.{Name}", super::Pointer::Const);

		Out.push(Common::LifecyclePhase::Row::Row {
			Name,

			Value: Lit.value as u32,

			Origin,
		});
	}

	Out
}

use Syntactic::TypeScript::Oxc::Ast::ast::{
	Expression, TSEnumDeclaration, TSEnumMemberName,
};
