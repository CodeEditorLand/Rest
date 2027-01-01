//! # Fact::Member::Events::Collector::Key_Name: the member name and start offset
//!
//! ## Contract
//!
//! - `Key_Name(&PropertyKey) -> Option<(String, u32)>`: the member name and its
//!   start offset when the key is static.
//!
//! ## Limits
//!
//! - Only a static identifier or static string-literal key is recognised.

impl<'a> EventsCollectorRow<'a> {
	/// The member name and its start offset when the key is static.
	pub(super) fn Key_Name(Key: &PropertyKey) -> Option<(String, u32)> {
		match Key {
			PropertyKey::StaticIdentifier(One) => {
				Some((One.name.to_string(), One.span.start))
			},

			PropertyKey::StaticStringLiteral(One) => {
				One.value
					.as_str()
					.map(|Each| (Each.to_string(), One.span.start))
			},

			_ => None,
		}
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::PropertyKey;

use super::EventsCollectorRow;
