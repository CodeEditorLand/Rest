//! # Rewrite::Resource::OutputFolder: swallow the lazy output-folder rejection
//!
//! ## Contract
//!
//! - `Fn(Text: &str) -> Outcome`: appends `.catch(() => undefined)` after the
//!   exact promise shape `.then(() => undefined)` via `Insert::Fn`.
//! - `MUST` use the module marker as evidence of a prior rewrite (mechanism:
//!   `Insert::Fn` stamp check returning `AlreadyPresent`).
//! - Refuses an absent, ambiguous or stale anchor as `Absent` (mechanism:
//!   `match` mapping `Insert::Outcome`).
//!
//! ## Limits
//!
//! - Does not check the module path or parse the text; the caller selects the
//!   module and the anchor is exact emitted text.
//! - `Absent` does not distinguish a missing anchor from an ambiguous anchor or
//!   a stale marker.
//!
//! Because: the folder is created lazily, so the rejection has no functional
//! effect but reports as an unhandled rejection on every window.

pub mod Owned;

pub mod Marker;


/// Swallow the one rejection the output folder creation can raise.
pub fn Fn(Text:&str) -> Outcome {
	let Anchor = crate::Rewrite::Shapes::Program::Substitute::OutputFolder_Shape::Fn();

	let Payload = crate::Rewrite::Shapes::Program::Substitute::OutputFolder_Catch_Handler::Fn();

	match crate::Insert::Fn::Fn(Text, &Anchor, &Payload, Marker) {
		crate::Insert::Outcome::Enum::Inserted(Each) => Outcome::Rewritten(Each),

		crate::Insert::Outcome::Enum::AlreadyPresent => Outcome::AlreadyPresent,

		// An ambiguous anchor is refused at the dispatcher: `Absent` is the
		// conservative answer here, and `Realize` turns it into a refusal.
		crate::Insert::Outcome::Enum::Absent(_)
		| crate::Insert::Outcome::Enum::Ambiguous(_)
		| crate::Insert::Outcome::Enum::Stale(_) => Outcome::Absent,
	}
}

use crate::Rewrite::Contract::Outcome::Enum as Outcome;
use crate::Rewrite::Resource::OutputFolder::Marker::Const as Marker;
