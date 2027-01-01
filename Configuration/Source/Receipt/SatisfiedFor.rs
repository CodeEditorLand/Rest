//! # Receipt::SatisfiedFor: whether this text is the realisation for this payload

/// Whether this text is the realisation for this payload.
pub fn Fn(Receipt: &Receipt, Payload: &str, Text: &str) -> bool {
	Receipt.Payload == Fingerprint(Payload) && Satisfied(Receipt, Text)
}

use super::{
	Fingerprint::Fn as Fingerprint,
	Receipt::ReceiptReceiptRow as Receipt,
	Satisfied::Fn as Satisfied,
};
