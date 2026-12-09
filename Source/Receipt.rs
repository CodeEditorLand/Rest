//! # Receipt: what was realised, not that a comment exists
//!
//! ## What this is
//!
//! A receipt binds a subject, the payload that was applied and the bytes that
//! resulted. `Satisfied` answers whether the text in hand **is** that
//! realisation, by digest, rather than whether it carries a marker.
//!
//! ## Why it exists
//!
//! Markers are text: a module can carry one because an older payload ran,
//! because a different product selected the same operation, or because someone
//! copied the comment. The marker now names its payload, which closes the
//! second case, but the authority is still the module's own text.
//!
//! A receipt makes the question answerable from evidence: is the output digest
//! of this text the one this operation produced for this payload?
//!
//! ## What it refuses
//!
//! - A receipt with an empty subject or payload: it identifies nothing.
//! - A text whose digest differs: `Satisfied` is false, so a stale module is
//!   re-realised rather than trusted.
//!
//! Implementation detail: the digest is the same FNV-1a the marker uses, so a
//! marker and a receipt can never disagree about a payload's identity. A
//! cryptographic digest belongs here when the store is qualified; this is a
//! value identity for comparison, not a security boundary.

/// One realisation, as evidence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
	/// What was realised: a module identity or a contract identity.
	pub Subject:String,

	/// The payload's digest.
	pub Payload:String,

	/// The output's digest.
	pub Output:String,
}

/// Build a receipt for one realisation.
///
/// `None` when the subject or the payload is empty: a receipt that names
/// nothing cannot be evidence of anything.
pub fn Fn(Subject:&str, Payload:&str, Output:&str) -> Option<Receipt> {
	match Subject.trim().is_empty() || Payload.is_empty() {
		true => None,

		false => {
			Some(Receipt {
				Subject:Subject.to_string(),

				Payload:Fingerprint(Payload),

				Output:Fingerprint(Output),
			})
		},
	}
}

/// Whether this text is the realisation the receipt describes.
pub fn Satisfied(Receipt:&Receipt, Text:&str) -> bool {
	Receipt.Output == Fingerprint(Text)
}

/// Whether this text is the realisation for this payload.
pub fn SatisfiedFor(Receipt:&Receipt, Payload:&str, Text:&str) -> bool {
	Receipt.Payload == Fingerprint(Payload) && Satisfied(Receipt, Text)
}

/// A stable fingerprint of one value.
pub fn Fingerprint(Value:&str) -> String {
	let mut Hash:u64 = 0xCBF2_9CE4_8422_2325;

	for Each in Value.as_bytes() {
		Hash ^= *Each as u64;

		Hash = Hash.wrapping_mul(0x0000_0100_0000_01B3);
	}

	format!("{:016x}", Hash)
}
