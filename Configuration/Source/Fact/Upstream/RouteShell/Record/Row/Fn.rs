//! # Fact::Upstream::RouteShell::Row::Fn: one `Row(...)` call as a row
//!
//! ## Contract
//!
//! - `Fn(<Key>, &CallExpression, &BTreeMap) -> Option<Row>`: builds one row
//!   from a `Row(Variant, Page, RouteID, Routes, Extra?)` call: the first three
//!   string arguments, the route-id array, the optional `Extra` object's `Boot`
//!   and `PackName`, and the embedder derived from the route's `Shape.Shell`
//!   (`desktop` for `Electron`/`Tauri`, else `browser`); `Origin` is left empty
//!   for the caller to fill.
//! - Refuses a call that is not the `Row` helper, or whose required arguments
//!   are missing or not strings, with `None` (mechanism: `Option`/`?`).
//!
//! ## Limits
//!
//! - Reads the `Extra` object's `Boot` and `PackName` keys only; any other
//!   extra key is ignored.
//! - Does not validate the route id against the catalog: an unknown id yields
//!   the `browser` embedder.

use std::collections::BTreeMap;

use oxc_ast::ast::{Argument, CallExpression, ObjectPropertyKind};

use super::Is_Row;
use super::super::super::Shape::Argument as Route_Argument;
use super::super::Embedder;
use super::super::super::Shape::{Boolean, Text};

/// Build one row from a `Row(Variant, Page, RouteID, Routes, Extra?)` call.
pub fn Fn(
	Key:&str,

	Call:&CallExpression<'_>,

	Catalog:&BTreeMap<String, String>,
) -> Option<Common::RouteShell::Row::Row> {
	if !Is_Row::Fn(&Call.callee) {
		return None;
	}

	let Variant = Route_Argument::Literal::Fn(Call.arguments.first()?)
		.unwrap_or_else(|| Key.to_string());

	let Page = Route_Argument::Literal::Fn(Call.arguments.get(1)?)?;

	let RouteID = Route_Argument::Literal::Fn(Call.arguments.get(2)?)?;

	let Routes = Route_Argument::Routes::Fn(Call.arguments.get(3)?)?;

	let mut Boot = false;

	let mut PackName = String::new();

	if let Some(Extra) = Call.arguments.get(4) {
		let Argument::ObjectExpression(Object) = Extra else {
			return None;
		};

		for ExtraProp in &Object.properties {
			let ObjectPropertyKind::ObjectProperty(ExtraProp) = ExtraProp
			else {
				continue;
			};

			let Some(Key) = super::super::super::Shape::Key::Fn(&ExtraProp.key)
			else {
				continue;
			};

			match Key.as_str() {
				"Boot" => {
					Boot = Boolean::Fn(&ExtraProp.value).unwrap_or(false)
				},

				"PackName" => {
					PackName = Text::Fn(&ExtraProp.value).unwrap_or_default();
				},

				_ => {},
			}
		}
	}

	let Desktop =
		Embedder::Fn::Fn(Catalog.get(&RouteID).map(String::as_str));

	Some(Common::RouteShell::Row::Row {
		Variant,

		Page,

		RouteID,

		Routes,

		Boot,

		PackName,

		Desktop,

		Origin:String::new(),
	})
}
