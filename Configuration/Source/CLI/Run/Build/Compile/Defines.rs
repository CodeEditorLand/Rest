//! # CLI::Run::Build::Compile::Defines: `KEY=VALUE` define arguments as fold rules
//!
//! ## Contract
//!
//! - `Fn(&[String]) -> Vec<Define::Rule::Struct>`: a dotted key
//!   (`import.meta.env.Render`) becomes an `Object`/`Member` rule on the
//!   receiver text before the last dot; a bare key (`__DEV__`) becomes a
//!   `Global` rule.
//!
//! ## Limits
//!
//! - A malformed or empty-key entry is skipped silently.

/// Turn `KEY=VALUE` define arguments into fold rules.
pub(super) fn Fn(Define: &[String]) -> Vec<crate::Define::Rule::DefineRuleRow> {
	Define
		.iter()
		.filter_map(|Each| {
			let (Key, Value) = Each.split_once('=')?;

			let Key = Key.trim();

			if Key.is_empty() {
				return None;
			}

			let Literal = Value.trim().to_string();

			match Key.rsplit_once('.') {
				Some((Object, Member)) if !Object.is_empty() => {
					Some(crate::Define::Rule::DefineRuleRow {
						Source: String::new(),

						Export: String::new(),

						Member: Member.to_string(),

						Object: Object.to_string(),

						Global: String::new(),

						Literal,
					})
				},

				_ => {
					Some(crate::Define::Rule::DefineRuleRow {
						Source: String::new(),

						Export: String::new(),

						Member: String::new(),

						Object: String::new(),

						Global: Key.to_string(),

						Literal,
					})
				},
			}
		})
		.collect()
}
