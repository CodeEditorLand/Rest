//! # Fact::Member::Events::Collector::Push: record one event row
//!
//! ## Contract
//!
//! - `Push(&mut self, <Name>, <At>, <Name_At>)`: records one event row when the
//!   name starts with `onDid`/`onWill`, a service is open and the member is a
//!   direct interface/class member (`Depth == 0`).
//!
//! ## Limits
//!
//! - `Module` is left empty; only `Line`, `Name`, `Service` and `Signature` are
//!   filled.

impl<'a> EventsCollectorRow<'a> {
	/// Record one event row when the name is an event, a service is open and
	/// the member is a direct interface/class member (`Depth == 0`).
	pub(super) fn Push(&mut self, Name: &str, At: Span, Name_At: u32) {
		if !(Name.starts_with("onDid") || Name.starts_with("onWill"))
			|| self.Service.is_empty()
			|| self.Depth > 0
		{
			return;
		}

		self.Out.push(Store::Lifecycle::Event::Type {
			// The member's own line: a decorator on the line above belongs to
			// the member's span, not to its declaration line.
			Line: self.Line(Name_At),

			Module: String::new(),

			Name: Name.to_string(),

			Service: self.Service.clone(),

			Signature: self.Slice(At.start, At.end).to_string(),
		});
	}
}

use Syntactic::TypeScript::Oxc::Span;

use super::EventsCollectorRow;
