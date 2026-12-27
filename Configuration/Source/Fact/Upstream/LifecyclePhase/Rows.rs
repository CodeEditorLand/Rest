//! # Fact::Upstream::LifecyclePhase::Rows: one enum body as name/value/origin rows
//!
//! ## Contract
//!
//! - `Fn(&TSEnumDeclaration, <Text>) -> Vec<Row>`: one row per enum member with
//!   a non-negative integer literal initializer, in declaration order: `Name`,
//!   `Value` and `Origin` (`<Pointer>:<line>` of the member).
//! - `MUST` carry the origin of every row through one line index of `<Text>`
//!   (mechanism: `Extract::Index` + `Extract::Origin`).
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
	Decl:&TSEnumDeclaration<'_>,

	Text:&str,
) -> Vec<Common::LifecyclePhase::Row::Row> {
	let mut Out:Vec<Common::LifecyclePhase::Row::Row> = Vec::new();

	let Lines = crate::Fact::Analysis::Match::Extract::Index::Struct::New(Text);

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

		Out.push(Common::LifecyclePhase::Row::Row {
			Name,

			Value:Lit.value as u32,

			Origin:crate::Fact::Analysis::Match::Extract::Origin::Fn(
				&Lines,
				super::Pointer::Const,
				Member.span().start,
			),
		});
	}

	Out
}

use Syntactic::TypeScript::Oxc::Ast::ast::{Expression, TSEnumDeclaration, TSEnumMemberName};
use Syntactic::TypeScript::Oxc::GetSpan;
