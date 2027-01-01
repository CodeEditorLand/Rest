//! # Receipt::Satisfied: whether this text is the realisation the receipt describes

/// Whether this text is the realisation the receipt describes.
pub fn Fn(Receipt: &Receipt, Text: &str) -> bool {
	Receipt.Output == Fingerprint(Text)
}

use super::{
	Fingerprint::Fn as Fingerprint,
	Receipt::ReceiptReceiptRow as Receipt,
};
