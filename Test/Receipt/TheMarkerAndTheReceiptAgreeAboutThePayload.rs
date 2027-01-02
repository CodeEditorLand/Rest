//! # Test::Receipt::TheMarkerAndTheReceiptAgreeAboutThePayload: the receipt's `Payload` equals the fingerprint of the payload

/// The receipt's `Payload` equals the fingerprint of the payload.
#[test]
pub fn Fn() {
	let Payload = "ExposeAccessor(instantiationService);";

	let Receipt = Receipt::Fn::Fn("module", Payload, "output")
		.expect("the receipt is built");

	assert_eq!(Receipt.Payload, Receipt::Fingerprint::Fn(Payload));
}

use LibraryRest::Receipt;
