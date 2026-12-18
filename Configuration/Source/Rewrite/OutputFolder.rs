//! # Rewrite::OutputFolder: swallow the lazy output-folder rejection
//!
//! ## What this is
//!
//! Appends `.catch(() => undefined)` after the exact promise shape
//! `.then(() => undefined)` in the output-services module.
//!
//! ## Why it exists
//!
//! The folder is created lazily on first channel write, so the rejection has no
//! functional effect; what it does have is an unhandled-rejection report on
//! every window. The anchor is the exact promise shape the build emits, so an
//! upstream change is `Absent` rather than a silent miss.
//!
//! ## What it refuses
//!
//! - A second rewrite: the marker is the evidence.
//! - An ambiguous or stale anchor: `Absent` (the dispatcher refuses it).

use super::Outcome;

/// The marker the output-services module carries.
pub const Marker:&str = Store::Vocabulary::Marker::Output_Folder_Catch;

/// Swallow the one rejection the output folder creation can raise.
pub fn Fn(Text:&str) -> Outcome {
	let Anchor = crate::Rewrite::Programs::OutputFolder_Shape();

	let Payload = crate::Rewrite::Programs::OutputFolder_Catch_Handler();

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
