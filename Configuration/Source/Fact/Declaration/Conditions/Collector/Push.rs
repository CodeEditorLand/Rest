//! # Fact::Declaration::Conditions::Collector::Push: record one condition row
//!
//! ## Contract
//!
//! - `Push(&mut self, <Kind>, <Start>)`: records one condition row at the
//!   1-based line of `Start`, with `Kind` and `Expression` both set to
//!   `<Kind>`.
//!
//! ## Limits
//!
//! - The line is counted from the text; `Module` and `Side` stay empty.

impl<'a> ConditionsCollectorRow<'a> {
	/// Record one condition row at the 1-based line of `Start`.
	pub(super) fn Push(&mut self, Kind: &str, Start: u32) {
		let At = (Start as usize).min(self.Text.len());

		let Line = self.Text[..At].bytes().filter(|Each| *Each == b'\n').count()
			as u32
			+ 1;

		self.Out.push(Store::Contract::Condition::Type {
			Derivation: String::from("oxc:condition"),

			Expression: Kind.to_string(),

			Kind: Kind.to_string(),

			Line: Some(Line),

			Module: String::new(),

			Side: String::new(),

			SourceSHA256: None,
		});
	}
}

use super::ConditionsCollectorRow;
