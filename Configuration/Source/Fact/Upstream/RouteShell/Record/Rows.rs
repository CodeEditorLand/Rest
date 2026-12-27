//! # Fact::Upstream::RouteShell::Rows: one `ShellTable` object as rows
//!
//! ## Contract
//!
//! - `Fn(&ObjectExpression, <Text>, <Relative>, &BTreeMap) -> Vec<Row>`: one
//!   row per property whose value is a `Row(...)` call, in source order, with
//!   its origin at the call's start offset.
//! - `MUST` keep declaration order (mechanism: iterate the object properties in
//!   source order).
//! - Refuses a malformed row by skipping it (mechanism: `Option`/`continue`).
//!
//! ## Limits
//!
//! - Reads a property value only when it is a call expression; a spread or
//!   computed key contributes no row.
//! - Does not deduplicate rows.

/// Build the rows of a `ShellTable` object expression in source order.
pub fn Fn(
	Table:&ObjectExpression<'_>,

	Text:&str,

	Relative:&str,

	Catalog:&BTreeMap<String, String>,
) -> Vec<Common::RouteShell::Row::Row> {
	let mut Out:Vec<Common::RouteShell::Row::Row> = Vec::new();

	let Lines = crate::Fact::Analysis::Match::Extract::Index::Struct::New(Text);

	for RowProp in &Table.properties {
		let ObjectPropertyKind::ObjectProperty(RowProp) = RowProp else {
			continue;
		};

		let Some(Key) = super::super::Shape::Key::Fn(&RowProp.key) else {
			continue;
		};

		let Expression::CallExpression(Call) = &RowProp.value else {
			continue;
		};

		let Some(mut Row) = super::Row::Fn::Fn(&Key, Call, Catalog) else {
			continue;
		};

		Row.Origin = crate::Fact::Analysis::Match::Extract::Origin::Fn(
			&Lines,
			Relative,
			RowProp.value.span().start,
		);

		Out.push(Row);
	}

	Out
}

use std::collections::BTreeMap;

use Syntactic::TypeScript::Oxc::Ast::ast::{Expression, ObjectExpression, ObjectPropertyKind};
use Syntactic::TypeScript::Oxc::GetSpan;
