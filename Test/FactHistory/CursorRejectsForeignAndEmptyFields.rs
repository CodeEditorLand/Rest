//! # Test::FactHistory::CursorRejectsForeignAndEmptyFields: the cursor record accepts only the exact external schema and refuses empty fields

/// The cursor record accepts only the exact external schema and refuses empty
/// fields.
#[test]
pub fn Fn() {
	let Valid = Cursor {
		Blob: "b".repeat(64),

		Date: "2026-01-01T00:00:00+00:00".to_string(),

		Rev: "a".repeat(40),
	};

	assert!(Valid.Validate().is_ok(), "a populated cursor is valid");

	assert_eq!(
		serde_json::to_string(&Valid).expect("the cursor serializes"),
		format!(
			r#"{{"Blob":"{}","Date":"2026-01-01T00:00:00+00:00","Rev":"{}"}}"#,
			"b".repeat(64),
			"a".repeat(40),
		),
		"the cursor keeps its Blob/Date/Rev field order"
	);

	let Decoded =
		serde_json::from_str::<Cursor>(r#"{"Blob":"b","Date":"d","Rev":"r"}"#)
			.expect("a matching cursor decodes");

	assert_eq!(
		Decoded,
		Cursor { Blob: "b".into(), Date: "d".into(), Rev: "r".into() }
	);

	assert!(
		serde_json::from_str::<Cursor>(
			r#"{"Blob":"b","Date":"d","Rev":"r","Extra":1}"#,
		)
		.is_err(),
		"an unknown field is refused"
	);

	assert!(
		serde_json::from_str::<Cursor>(r#"{"Blob":"b","Rev":"r"}"#).is_err(),
		"a missing Date field is refused"
	);

	let Empty_Blob =
		Cursor { Blob: String::new(), Date: "d".into(), Rev: "r".into() };

	assert!(Empty_Blob.Validate().is_err(), "an empty Blob is refused");

	let Empty_Date =
		Cursor { Blob: "b".into(), Date: String::new(), Rev: "r".into() };

	assert!(Empty_Date.Validate().is_err(), "an empty Date is refused");

	let Empty_Rev =
		Cursor { Blob: "b".into(), Date: "d".into(), Rev: String::new() };

	assert!(Empty_Rev.Validate().is_err(), "an empty Rev is refused");
}

use LibraryRest::Fact::Scan::History::Contract::Cursor::ContractCursor as Cursor;
