//! # Fact::Declaration::Schemas::Collector::Push_Member: append one member from its span
//!
//! ## Contract
//!
//! - `Push_Member(&mut self, <One>, <Span>)`: appends one member from its span
//!   and extends holes with its type text.
//!
//! ## Limits
//!
//! - An empty member text is skipped.

impl<'a> SchemasCollectorRow<'a> {
	/// Append one member from its span and extend holes with its type text.
	pub(crate) fn Push_Member(
		&mut self,

		One: &mut Store::Contract::Schema::Type,

		Span: Span,
	) {
		let Text = self.Slice(Span.start, Span.end);

		if Text.is_empty() {
			return;
		}

		One.Members.push(Store::Contract::Schema::Member {
			Kind: MemberKind::Fn(&Text).to_string(),

			Name: MemberName::Fn(&Text),

			Signature: Text.clone(),
		});

		One.Holes.extend(self.Holes_Of(&Text));
	}
}

use Syntactic::TypeScript::Oxc::Span;

use super::super::{
	super::{MemberKind, MemberName},
	SchemasCollectorRow,
};
