//! # Fact::RouteShell::Row: one `Row(...)` call as a row
//!
//! ## Contract
//!
//! - `Fn(<Key>, &CallExpression, &BTreeMap) -> Option<Row>`: builds one row
//!   from a `Row(Variant, Page, RouteID, Routes, Extra?)` call: the first
//!   three string arguments, the route-id array, the optional `Extra` object's
//!   `Boot` and `PackName`, and the embedder derived from the route's
//!   `Shape.Shell` (`desktop` for `Electron`/`Tauri`, else `browser`); `Origin`
//!   is left empty for the caller to fill.
//! - Refuses a call that is not the `Row` helper, or whose required arguments
//!   are missing or not strings, with `None` (mechanism: `Option`/`?`).
//!
//! ## Limits
//!
//! - Reads the `Extra` object's `Boot` and `PackName` keys only; any other
//!   extra key is ignored.
//! - Does not validate the route id against the catalog: an unknown id yields
//!   the `browser` embedder.
//!
//! Implementation detail: `Is_Row` is the callee check `Fn` uses; it is private
//! to this file.

use std::collections::BTreeMap;

use oxc_ast::ast::{
	Argument,
	CallExpression,
	Expression,
	ObjectPropertyKind,
};

/// Build one row from a `Row(Variant, Page, RouteID, Routes, Extra?)` call.
pub fn Fn(
	Key:&str,

	Call:&CallExpression<'_>,

	Catalog:&BTreeMap<String, String>,
) -> Option<Common::RouteShell::Row::Row> {
	if !Is_Row(&Call.callee) {
		return None;
	}

	let Variant = super::Argument::Literal::Fn(Call.arguments.first()?)
		.unwrap_or_else(|| Key.to_string());

	let Page = super::Argument::Literal::Fn(Call.arguments.get(1)?)?;

	let RouteID = super::Argument::Literal::Fn(Call.arguments.get(2)?)?;

	let Routes = super::Argument::Routes::Fn(Call.arguments.get(3)?)?;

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

			let Some(Key) = super::Key::Fn(&ExtraProp.key) else {
				continue;
			};

			match Key.as_str() {
				"Boot" => {
					Boot = super::Boolean::Fn(&ExtraProp.value)
						.unwrap_or(false)
				},

				"PackName" => {
					PackName =
						super::Text::Fn(&ExtraProp.value).unwrap_or_default();
				},

				_ => {},
			}
		}
	}

	let Desktop = super::Embedder::Fn(Catalog.get(&RouteID).map(String::as_str));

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

/// Whether a call callee is the `Row` helper.
fn Is_Row(Callee:&Expression<'_>) -> bool {
	match Callee {
		Expression::Identifier(Ident) => Ident.name.as_str() == "Row",

		_ => false,
	}
}
