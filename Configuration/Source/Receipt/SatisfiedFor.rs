//! # Receipt::SatisfiedFor: whether this text is the realisation for this payload

use super::Fingerprint::Fn as Fingerprint;
use super::Receipt::Struct as Receipt;
use super::Satisfied::Fn as Satisfied;

/// Whether this text is the realisation for this payload.
pub fn Fn(Receipt:&Receipt, Payload:&str, Text:&str) -> bool {
	Receipt.Payload == Fingerprint(Payload) && Satisfied(Receipt, Text)
}
