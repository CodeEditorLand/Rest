//! # Fact::Member::Menus::Collector::Push: record one item row
//!
//! ## Contract
//!
//! - `Push(&mut self, <Fields>, <Line>)`: records one item row at the call's
//!   1-based line.
//!
//! ## Limits
//!
//! - `Module` is left empty.

use super::super::Fields::Struct as Fields;
use super::Struct;

impl<'a, 'c> Struct<'a, 'c> {
	/// Record one item row at the call's 1-based line.
	pub(super) fn Push(&mut self, Fields:Fields, Line:u32) {
		self.Out.push(Store::Inventory::Menu::Type {
			Command:Fields.Command,

			Group:Fields.Group,

			Line:Some(Line),

			Module:String::new(),

			When:Fields.When,
		});
	}
}
