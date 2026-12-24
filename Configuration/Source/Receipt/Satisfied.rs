//! # Receipt::Satisfied: whether this text is the realisation the receipt describes

use super::Fingerprint::Fn as Fingerprint;
use super::Receipt::Struct as Receipt;

/// Whether this text is the realisation the receipt describes.
pub fn Fn(Receipt:&Receipt, Text:&str) -> bool {
	Receipt.Output == Fingerprint(Text)
}
