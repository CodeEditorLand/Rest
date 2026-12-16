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

	/// The marker is present for a different payload.
	///
	/// A comment says a mutation ran; it does not say which payload ran. If the
	/// selected payload changed, the module carries the marker of an older
	/// realisation and re-inserting would duplicate it.
	Stale(String),

	/// The anchor occurs more than once, so the insertion point is ambiguous.
	///
	/// A first-match rule turns an upstream duplication into a silent edit of
	/// the wrong site. The count is reported so the caller can narrow the
	/// anchor.
	Ambiguous(usize),
}

/// Insert a payload after the first occurrence of an anchor.
pub fn Fn(Text:&str, Anchor:&str, Payload:&str, Marker:&str) -> Outcome {
	// The fingerprint lives inside the comment: a bare hex digest after `*/`
	// starts with a digit often enough to be parsed as a number.
	let Head = match Marker.strip_suffix("*/") {
		Some(Each) => Each.trim_end().to_string(),

		None => Marker.to_string(),
	};

	let Stamp = match Marker.ends_with("*/") {
		true => format!("{} payload:{} */", Head, Fingerprint(Payload)),

		false => format!("{} payload:{}", Head, Fingerprint(Payload)),
	};

	match Text.contains(&Stamp) {
		true => {
			return Outcome::AlreadyPresent;
		},

		// The marker names this operation but a different payload: the module
		// carries an older realisation, and re-inserting would duplicate it.
		false => {
			match Text.contains(&Head) {
				true => {
					return Outcome::Stale(Head);
				},

				false => {},
			}
		},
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

	Result.push_str(&Stamp);

	Result.push('\n');

	Result.push_str(Payload);

	Result.push_str(&Text[At..]);

	Outcome::Inserted(Result)
}

/// A stable fingerprint of one payload, so a marker can name what it marks.
fn Fingerprint(Payload:&str) -> String {
	let mut Hash:u64 = 0xCBF2_9CE4_8422_2325;

	for Each in Payload.as_bytes() {
		Hash ^= *Each as u64;

		Hash = Hash.wrapping_mul(0x0000_0100_0000_01B3);
	}

	format!("{:016x}", Hash)
}
