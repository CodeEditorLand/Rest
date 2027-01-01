//! # Receipt::Fn: build a receipt for one realisation

/// Build a receipt for one realisation.
///
/// `None` when the subject is empty or whitespace-only, or the payload is
/// empty: a receipt that names nothing cannot be evidence of anything.
pub fn Fn(Subject: &str, Payload: &str, Output: &str) -> Option<Receipt> {
	match Subject.trim().is_empty() || Payload.is_empty() {
		true => None,

		false => {
			Some(Receipt {
				Output: Fingerprint(Output),

				Payload: Fingerprint(Payload),

				Subject: Subject.to_string(),
			})
		},
	}
}

use super::{
	Fingerprint::Fn as Fingerprint,
	Receipt::ReceiptReceiptRow as Receipt,
};
