//! # Insert::Fn: insert a payload after the first occurrence of an anchor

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

use super::Fingerprint::Fn as Fingerprint;
use super::Outcome::Enum as Outcome;
