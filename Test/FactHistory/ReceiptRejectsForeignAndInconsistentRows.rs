//! # Test::FactHistory::ReceiptRejectsForeignAndInconsistentRows: receipt decoding accepts only the exact report schema and `Validate` refuses inconsistent rows

/// Receipt decoding accepts only the exact report schema and `Validate` refuses
/// inconsistent rows.
#[test]
pub fn Fn() {
	let IDs = vec!["command|c".to_string(), "service|s".to_string()];

	let Digest = Projective::File::Digest_Of::Fn(&IDs.join("\n"));

	let Valid = Receipt {
		Rev: "a".repeat(40),

		Date: "2026-01-01T00:00:00+00:00".into(),

		Blob: "b".repeat(64),

		Digest: Digest.clone(),

		Scanned: 1,

		Skipped: 0,

		Services: 1,

		Channels: 0,

		Commands: 1,

		Schemas: 0,

		IDs: IDs.clone(),
	};

	assert!(Valid.Validate().is_ok(), "a consistent receipt is valid");

	let JSON = serde_json::to_string(&Valid).expect("the receipt serializes");

	let Decoded =
		serde_json::from_str::<Receipt>(&JSON).expect("the receipt decodes");

	assert!(Decoded.Validate().is_ok(), "the round-tripped receipt is valid");

	let Foreign = JSON.replacen('}', r#","Extra":1}"#, 1);

	assert!(
		serde_json::from_str::<Receipt>(&Foreign).is_err(),
		"an unknown field is refused"
	);

	let mut Unsorted = Valid.clone();

	Unsorted.IDs = vec!["service|s".into(), "command|c".into()];

	assert!(Unsorted.Validate().is_err(), "unsorted IDs are refused");

	let mut Duplicate = Valid.clone();

	Duplicate.IDs = vec!["service|s".into(), "service|s".into()];

	assert!(Duplicate.Validate().is_err(), "duplicated IDs are refused");

	let mut Wrong_Digest = Valid.clone();

	Wrong_Digest.Digest = "0".repeat(64);

	assert!(Wrong_Digest.Validate().is_err(), "a mismatched digest is refused");

	let mut Empty_Rev = Valid.clone();

	Empty_Rev.Rev.clear();

	assert!(Empty_Rev.Validate().is_err(), "an empty Rev is refused");

	let mut Empty_Date = Valid.clone();

	Empty_Date.Date.clear();

	assert!(Empty_Date.Validate().is_err(), "an empty Date is refused");

	let mut Empty_Blob = Valid.clone();

	Empty_Blob.Blob.clear();

	assert!(Empty_Blob.Validate().is_err(), "an empty Blob is refused");

	let mut Empty_Digest = Valid.clone();

	Empty_Digest.Digest.clear();

	assert!(Empty_Digest.Validate().is_err(), "an empty Digest is refused");
}

use LibraryRest::Fact::Scan::History::Contract::Receipt::ContractReceipt as Receipt;
