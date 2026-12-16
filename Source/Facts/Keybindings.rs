//! # Facts::Keybindings: the keybinding rules the source registers
//!
//! ## What this is
//!
//! Every `KeybindingsRegistry.registerKeybindingRule({...})` or
//! `registerCommandAndKeybindingRule({...})` call in the pinned upstream
//! source: the command id, the key expression text, the when-clause text, the
//! platform text (empty when absent), the module and the line.
//!
//! ## Why it exists
//!
//! Keybindings are part of the command surface an Element must keep or
//! decide; deriving them from source lets `Every_Keybinding_Is_Modelled`
//! compare the `Keybinding` table against the source.
//!
//! ## What it refuses
//!
//! - A rule without an `id` property: not a declared keybinding.
//! - A file that does not parse: counted as skipped by the Scan, never guessed
//!   at.
//!
//! The pattern is the `Keybindings` row in `Facts::Kinds::Defaults()`
//! (`Callee: registerKeybindingRule,registerCommandAndKeybindingRule`,
//! `Arg: 0.id`, `Value: Const`); the generic `Facts::Match` matcher resolves
//! the file-level string consts and extracts the properties.

/// Collect the registered keybinding rules from one parsed program.
pub fn From<'a>(
	Text:&'a str,

	Program:&oxc_ast::ast::Program<'a>,
) -> Vec<Store::Keybinding::Type> {
	let Kinds = crate::Facts::Kinds::Defaults();

	crate::Facts::Match::From(Text, Program, &Kinds)
		.into_iter()
		.filter(|Hit| Hit.Id == "Keybindings")
		.filter_map(|Hit| {
			let Command = Hit.Key.clone();

			let Key = Hit
				.Props
				.iter()
				.find(|(Name, _)| {
					matches!(
						Name.as_str(),
						"primary" | "keybinding" | "secondary"
					)
				})
				.map(|(_, Value)| Value.clone())
				.unwrap_or_default();

			if Command.is_empty() || Key.is_empty() {
				return None;
			}

			let When = Hit
				.Props
				.iter()
				.find(|(Name, _)| Name == "when")
				.map(|(_, Value)| Value.clone())
				.unwrap_or_default();

			let Platform = Hit
				.Props
				.iter()
				.find(|(Name, _)| Name == "platform")
				.map(|(_, Value)| Value.clone())
				.unwrap_or_default();

			Some(Store::Keybinding::Type {
				Command,

				Key,

				When,

				Platform,

				Module:String::new(),

				Line:Some(Hit.Call_Line),
			})
		})
		.collect()
}
