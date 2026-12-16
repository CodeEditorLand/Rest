//! # Facts::Menus: the menu items the source appends
//!
//! ## What this is
//!
//! Every `MenuRegistry.appendMenuItem(MenuId.X, { command, group, when, ... })`
//! call in the pinned upstream source: the command id (a string literal or the
//! source text of the expression), the group text, the when-clause text, the
//! module and the line.
//!
//! ## Why it exists
//!
//! Menu contributions are part of the command surface an Element must keep or
//! decide; deriving them from source lets `Every_Menu_Is_Modelled` compare the
//! `Menu` table against the source.
//!
//! ## What it refuses
//!
//! - A call without a second object argument or without a `command`: not a menu
//!   item.
//! - A file that does not parse: counted as skipped by the Scan, never guessed
//!   at.
//!
//! The pattern is the `Menus` row in `Facts::Kinds::Defaults()`
//! (`Callee: appendMenuItem,appendMenuItems`, `Arg: 1.command`, `Value: Text`);
//! the generic `Facts::Match` matcher extracts the object properties.

/// Collect the appended menu items from one parsed program.
pub fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Menu::Type> {
	let Kinds = crate::Facts::Kinds::Defaults();

	crate::Facts::Match::From(Text, Program, &Kinds)
		.into_iter()
		.filter(|Hit| Hit.Id == "Menus")
		.filter_map(|Hit| {
			let Command = Hit
				.Props
				.iter()
				.find(|(Name, _)| Name == "command")
				.map(|(_, Value)| Value.clone())
				.unwrap_or_default();

			if Command.is_empty() {
				return None;
			}

			let Group = Hit
				.Props
				.iter()
				.find(|(Name, _)| Name == "group")
				.map(|(_, Value)| Value.clone())
				.unwrap_or_default();

			let When = Hit
				.Props
				.iter()
				.find(|(Name, _)| Name == "when")
				.map(|(_, Value)| Value.clone())
				.unwrap_or_default();

			Some(Store::Menu::Type {
				Command,

				Group,

				When,

				Module:String::new(),

				Line:Some(Hit.Call_Line),
			})
		})
		.collect()
}
