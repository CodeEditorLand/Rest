//! # Fact::Declaration::Commands::Collector::Push_With: record one command row
//!
//! ## Contract
//!
//! - `Push_With(&mut self, <ID>, <Start>, <Derivation>)`: records one command
//!   row with an explicit derivation at the 1-based line of `Start`.
//! - `MUST` skip an empty id: `registerKeybindingRule({ id: '' })` is a
//!   keybinding-only rule, not a command registration (mechanism: early return
//!   before the row is pushed).
//!
//! ## Limits
//!
//! - `Module` and `Side` are left empty; `SourceSHA256` is `None`.

impl<'a, 'e> CommandsCollectorRow<'a, 'e> {
	/// Record one command row with an explicit derivation at the 1-based line
	/// of `Start`.
	pub(super) fn Push_With(&mut self, ID: &str, Start: u32, Derivation: &str) {
		// An empty id is not a command: upstream uses
		// `registerKeybindingRule({ id: '' })` for keybinding-only rules. A row
		// with an empty id is refused by `Store::Contract::Command::Validate`,
		// which would fail the whole commands table write.
		if ID.is_empty() {
			return;
		}

		let At = (Start as usize).min(self.Text.len());

		let Line = self.Text[..At].bytes().filter(|Each| *Each == b'\n').count()
			as u32
			+ 1;

		self.Out.push(Store::Contract::Command::Type {
			Derivation: String::from(Derivation),

			ID: ID.to_string(),

			Line: Some(Line),

			Module: String::new(),

			Side: String::new(),

			SourceSHA256: None,
		});
	}
}

use super::CommandsCollectorRow;
