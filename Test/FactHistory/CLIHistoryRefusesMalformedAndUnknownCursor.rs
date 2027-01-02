//! # Test::FactHistory::CLIHistoryRefusesMalformedAndUnknownCursor: the `History` CLI verb refuses a malformed, foreign or unknown-revision cursor and a corrupted receipt file

/// The `History` CLI verb refuses a malformed, foreign or unknown-revision
/// cursor and a corrupted receipt file.
#[test]
pub fn Fn() {
	let Root = Editor();

	let Binary = env!("CARGO_BIN_EXE_Rest");

	let Scratch =
		tempfile::tempdir().expect("the scratch directory is created");

	let Out = Scratch.path().join("app.jsonl");

	let Cursor = Scratch.path().join("app.cursor.json");

	let Run = |Extra: &[&str]| -> std::process::Output {
		let Output = std::process::Command::new(Binary)
			.args([
				"History",
				"src/vs/code/electron-main/app.ts",
				"--Out",
				Out.to_str().expect("the out path is utf-8"),
				"--Cursor",
				Cursor.to_str().expect("the cursor path is utf-8"),
				"--GitRoot",
				Root.to_str().expect("the git root is utf-8"),
			])
			.args(Extra)
			.output()
			.expect("the Rest binary runs");

		Output
	};

	let First = Run(&[]);

	assert!(
		First.status.success(),
		"the first run succeeds: {}",
		String::from_utf8_lossy(&First.stderr)
	);

	let Lines = std::fs::read_to_string(&Out)
		.expect("the receipt file is read")
		.lines()
		.count();

	let Valid_Out =
		std::fs::read_to_string(&Out).expect("the receipt file is read");

	let Valid_Cursor =
		std::fs::read_to_string(&Cursor).expect("the cursor is read");

	let Cursor_Value: serde_json::Value =
		serde_json::from_str(&Valid_Cursor).expect("the cursor parses");

	let Object = Cursor_Value.as_object().expect("the cursor is an object");

	assert_eq!(
		Object.len(),
		3,
		"the cursor carries exactly Blob, Date and Rev"
	);

	for Key in ["Blob", "Date", "Rev"] {
		assert!(
			Object
				.get(Key)
				.and_then(serde_json::Value::as_str)
				.is_some_and(|Value| !Value.is_empty()),
			"the cursor carries a non-empty {Key}"
		);
	}

	let Refused = |Output: &std::process::Output, Needle: &str| {
		assert!(!Output.status.success(), "the run is refused");

		assert!(
			String::from_utf8_lossy(&Output.stderr).contains(Needle),
			"the refusal names {Needle}: {}",
			String::from_utf8_lossy(&Output.stderr)
		);
	};

	std::fs::write(&Cursor, b"{ not json")
		.expect("a malformed cursor is written");

	Refused(&Run(&[]), "cursor parse");

	std::fs::write(&Cursor, r#"{"Blob":"b","Date":"d","Rev":"r","Extra":1}"#)
		.expect("a foreign cursor is written");

	Refused(&Run(&[]), "cursor parse");

	std::fs::write(&Cursor, r#"{"Blob":"","Date":"d","Rev":"r"}"#)
		.expect("an empty-field cursor is written");

	Refused(&Run(&[]), "cursor");

	std::fs::write(
		&Cursor,
		r#"{"Blob":"b","Date":"d","Rev":"0000000000000000000000000000000000000000"}"#,
	)
	.expect("an unknown-revision cursor is written");

	Refused(&Run(&[]), "not in the history");

	assert_eq!(
		std::fs::read_to_string(&Out)
			.expect("the receipt file is read")
			.lines()
			.count(),
		Lines,
		"a refused cursor appends no receipt line"
	);

	std::fs::write(&Cursor, &Valid_Cursor)
		.expect("the valid cursor is restored");

	std::fs::write(&Out, "{\"Rev\":\"broken\"}\n")
		.expect("a malformed receipt is written");

	Refused(&Run(&[]), "receipt parse");

	let mut Receipt_Value: serde_json::Value = serde_json::from_str(
		Valid_Out.lines().next().expect("a receipt line is present"),
	)
	.expect("the receipt line parses");

	Receipt_Value["Digest"] = serde_json::Value::String("0".repeat(64));

	std::fs::write(
		&Out,
		format!(
			"{}\n",
			serde_json::to_string(&Receipt_Value)
				.expect("the mutated receipt serializes")
		),
	)
	.expect("a mismatched-digest receipt is written");

	Refused(&Run(&[]), "receipt invalid");
}

use crate::Support::Editor::Fn as Editor;
