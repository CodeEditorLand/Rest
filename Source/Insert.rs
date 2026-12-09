//! # Insert: one statement after a named anchor
//!
//! ## What this is
//!
//! Finds the first occurrence of an exact anchor and inserts a payload
//! immediately after it, under a marker. `Absent` when the anchor is gone,
//! `AlreadyPresent` when the marker is there.
//!
//! ## Why it exists
//!
//! Several Output transforms add one statement at a known point - an import at
//! the top of a module, a call right after the service container is created.
//! They did it with a regular expression over emitted text, so a rename or a
//! reformat silently skipped the insertion. Naming the anchor exactly and
//! reporting its absence turns that silence into a fact the build can refuse.
//!
//! ## What it refuses
//!
//! - A missing anchor: `Absent`, with the anchor's text, never a silent skip.
//! - A second insertion: the marker is the evidence.
//! - A regex anchor: this module matches literal text. An anchor that has to
//!   recognise a structure belongs in `Patch`, computed from an AST node.
//!
//! Implementation detail: the payload is inserted on its own line after the
//! anchor, which must therefore be a whole statement or line prefix the caller
//! has verified. Nothing is re-indented.

/// What one insertion did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
	/// The text with the payload inserted.
	Inserted(String),

	/// The marker was already present.
	AlreadyPresent,

	/// The anchor was not found.
	Absent(String),

	/// The anchor occurs more than once, so the insertion point is ambiguous.
	///
	/// A first-match rule turns an upstream duplication into a silent edit of
	/// the wrong site. The count is reported so the caller can narrow the
	/// anchor.
	Ambiguous(usize),
}

/// Insert a payload after the first occurrence of an anchor.
pub fn Fn(Text:&str, Anchor:&str, Payload:&str, Marker:&str) -> Outcome {
	match Text.contains(Marker) {
		true => {
			return Outcome::AlreadyPresent;
		},

		false => {},
	}

	let Occurrences = Text.matches(Anchor).count();

	match Occurrences {
		0 => {
			return Outcome::Absent(Anchor.to_string());
		},

		1 => {},

		_ => {
			return Outcome::Ambiguous(Occurrences);
		},
	}

	let At = match Text.find(Anchor) {
		Some(Each) => Each + Anchor.len(),

		None => {
			return Outcome::Absent(Anchor.to_string());
		},
	};

	let mut Result =
		String::with_capacity(Text.len() + Payload.len() + Marker.len() + 2);

	Result.push_str(&Text[..At]);

	Result.push('\n');

	Result.push_str(Marker);

	Result.push('\n');

	Result.push_str(Payload);

	Result.push_str(&Text[At..]);

	Outcome::Inserted(Result)
}
