//! # Fact::Declaration::Commands::Collector::Push_With: record one command row
//!
//! ## Contract
//!
//! - `Push_With(&mut self, <ID>, <Start>, <Derivation>)`: records one command
//!   row with an explicit derivation at the 1-based line of `Start`.
//!
//! ## Limits
//!
//! - `Module` and `Side` are left empty; `SourceSHA256` is `None`.

impl<'a, 'e> Struct<'a, 'e> {

	/// Record one command row with an explicit derivation at the 1-based line
	/// of `Start`.
	pub(super) fn Push_With(&mut self, ID:&str, Start:u32, Derivation:&str) {
		let At = (Start as usize).min(self.Text.len());

		let Line = self.Text[..At].bytes().filter(|Each| *Each == b'\n').count()

			as u32
			+ 1;

		self.Out.push(Store::Contract::Command::Type {
			Derivation:String::from(Derivation),

			ID:ID.to_string(),

			Line:Some(Line),

			Module:String::new(),

			Side:String::new(),

			SourceSHA256:None,
		});
	}
}

use super::Struct;
