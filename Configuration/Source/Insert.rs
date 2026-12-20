//! # Insert: one statement after a named anchor
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Anchor>, <Payload>, <Marker>) -> Outcome`: finds the single
//!   occurrence of the literal `<Anchor>` and inserts `<Payload>` on its own
//!   line after it, under a marker stamped with the payload fingerprint.
//! - `Outcome::Inserted(<Text>)`: the rewritten module; `AlreadyPresent` when
//!   the stamped marker is present; `Stale(<Head>)` when the marker head is
//!   present with a different payload fingerprint; `Absent(<Anchor>)` when the
//!   anchor is missing; `Ambiguous(<Count>)` when it occurs more than once.
//! - `MUST` put the fingerprint inside the marker comment, not after `*/`
//!   (mechanism: `Marker::strip_suffix("*/")`).
//! - Refuses a missing anchor as a silent skip: returns `Absent` with the
//!   anchor text (mechanism: `Outcome`).
//! - Refuses an ambiguous anchor: returns `Ambiguous` with the occurrence count
//!   (mechanism: `Text::matches(...).count()` + `match`).
//! - Refuses a stale marker for a different payload: returns `Stale`
//!   (mechanism: marker-head `contains` + `match`).
//!
//! ## Limits
//!
//! - Matches literal text, not a structure; an anchor that has to recognise a
//!   structure belongs in `Patch`, computed from an AST node.
//! - Does not re-indent the payload; the anchor must be a whole statement or
//!   line prefix the caller has verified.
//! - The fingerprint is a 64-bit FNV-1a hash, not cryptographic.
//!
//! Implementation detail: the payload is inserted on its own line after the
//! anchor, which must therefore be a whole statement or line prefix the caller
//! has verified. Nothing is re-indented.
//!
//! Because: regex-based insertion silently skipped on a rename or reformat;
//! naming the anchor exactly turns that silence into a fact the build can
//! refuse.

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
