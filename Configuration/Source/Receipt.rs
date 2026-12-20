//! # Receipt: what was realised, not that a comment exists
//!
//! ## Contract
//!
//! - `Fn(Subject: &str, Payload: &str, Output: &str) -> Option<Receipt>`:
//!   builds a receipt with the subject and the fingerprints of the payload and
//!   output.
//! - `Satisfied(Receipt: &Receipt, Text: &str) -> bool`: whether `<Text>`'s
//!   fingerprint equals the receipt's `Output`.
//! - `SatisfiedFor(Receipt: &Receipt, Payload: &str, Text: &str) -> bool`:
//!   whether `<Text>` matches the receipt's `Output` and `<Payload>` matches
//!   its `Payload` fingerprint.
//! - `Fingerprint(Value: &str) -> String`: the stable 64-bit FNV-1a fingerprint
//!   of `<Value>` as 16 lowercase hex digits.
//! - Refuses an empty or whitespace-only subject, or an empty payload: `Fn`
//!   returns `None` (mechanism: `match` on `trim().is_empty()`/`is_empty`).
//! - Refuses a text whose digest differs: `Satisfied` is false, so a stale
//!   module is re-realised rather than trusted.
//!
//! ## Limits
//!
//! - The fingerprint is FNV-1a, a value identity for comparison, not a
//!   cryptographic digest or a security boundary.
//! - `Payload` is checked for emptiness without trimming; `Subject` is trimmed.
//!
//! Implementation detail: the digest is the same FNV-1a the marker uses, so a
//! marker and a receipt can never disagree about a payload's identity.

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
/// `None` when the subject is empty or whitespace-only, or the payload is
/// empty: a receipt that names nothing cannot be evidence of anything.
pub fn Fn(Subject:&str, Payload:&str, Output:&str) -> Option<Receipt> {

	match Subject.trim().is_empty() || Payload.is_empty() {
		true => None,

		false => {
			Some(Receipt {
				Output:Fingerprint(Output),

				Payload:Fingerprint(Payload),

				Subject:Subject.to_string(),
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
