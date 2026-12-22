//! # Rewrite::OutputFolder: swallow the lazy output-folder rejection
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

use super::Outcome;

/// The tree-relative module this rewrite owns, for a live watch to recompile
/// from source before realising.
pub const Owned:&str =
	"vs/workbench/contrib/output/browser/outputServices.js";

/// The marker the output-services module carries.
pub const Marker:&str = Store::Vocabulary::Marker::Output_Folder_Catch;

/// Swallow the one rejection the output folder creation can raise.
pub fn Fn(Text:&str) -> Outcome {
	let Anchor = crate::Rewrite::Program::OutputFolder_Shape();

	let Payload = crate::Rewrite::Program::OutputFolder_Catch_Handler();

	match crate::Insert::Fn(Text, &Anchor, &Payload, Marker) {
		crate::Insert::Outcome::Inserted(Each) => Outcome::Rewritten(Each),

		crate::Insert::Outcome::AlreadyPresent => Outcome::AlreadyPresent,

		// An ambiguous anchor is refused at the dispatcher: `Absent` is the
		// conservative answer here, and `Realize` turns it into a refusal.
		crate::Insert::Outcome::Absent(_)
		| crate::Insert::Outcome::Ambiguous(_)
		| crate::Insert::Outcome::Stale(_) => Outcome::Absent,
	}
}
