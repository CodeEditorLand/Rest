//! # Fact::Member::Menus::Fields_Of: read command, group and when from an item object
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Object>, <Consts>) -> Option<Fields>`: reads `command`,
//!   `group` and `when` from an item object; `None` when the command is missing
//!   or empty.
//!
//! ## Limits
//!
//! - Only static identifier object keys are read; a missing `group` or `when`
//!   yields an empty string.

/// Read `command`, `group` and `when` from an item object; `None` when the
/// command is missing or empty.
pub(super) fn Fn(
	Text: &str,

	Object: &ObjectExpression<'_>,

	Consts: &BBTreeMap<String, String>,
) -> Option<Fields> {
	let Command = Command::Fn(Text, Property::Fn(Object, "command")?, Consts);

	if Command.is_empty() {
		return None;
	}

	let Group = Property::Fn(Object, "group")
		.map(|Each| Text::Fn(Text, Each))
		.unwrap_or_default();

	Some(Fields {
		Command,
		Group,
		When: Property::Fn(Object, "when")
			.map(|Each| Text::Fn(Text, Each))
			.unwrap_or_default(),
	})
}

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::Oxc::Ast::ast::ObjectExpression;

use super::{Command, Fields::MenusFieldsRow as Fields, Property, Text};
