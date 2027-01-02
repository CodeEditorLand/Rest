//! # Test::FactHistory::CLIHistoryResumesAndEmitsJSON: the `History` CLI verb replays with a resumable cursor and emits JSON

/// The `History` CLI verb replays with a resumable cursor and emits JSON.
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

		assert!(
			Output.status.success(),
			"Rest History failed: {}",
			String::from_utf8_lossy(&Output.stderr)
		);

		Output
	};

	let First = Run(&[]);

	let First_Lines = std::fs::read_to_string(&Out)
		.expect("the receipt file is written")
		.lines()
		.count();

	assert!(
		First_Lines > 0,
		"the first run writes receipt lines (got {First_Lines})"
	);

	assert!(Cursor.exists(), "the first run writes a cursor");

	assert!(
		String::from_utf8_lossy(&First.stdout).contains("replayed="),
		"the first run prints a summary"
	);

	let Second = Run(&[]);

	assert!(
		String::from_utf8_lossy(&Second.stdout).contains("replayed=0"),
		"the second run replays nothing"
	);

	assert_eq!(
		std::fs::read_to_string(&Out)
			.expect("the receipt file is read")
			.lines()
			.count(),
		First_Lines,
		"the second run appends 0 new lines"
	);

	let JSON = Run(&["--JSON"]);

	let Value: serde_json::Value =
		serde_json::from_slice(&JSON.stdout).expect("the JSON output parses");

	assert!(
		Value.get("Receipts").expect("the Receipts key is present").is_array(),
		"Receipts is an array"
	);

	assert!(
		Value.get("Timeline").expect("the Timeline key is present").is_array(),
		"Timeline is an array"
	);

	assert!(
		Value.get("Changes").expect("the Changes key is present").is_array(),
		"Changes is an array"
	);

	assert!(
		!Value["Receipts"].as_array().expect("Receipts is an array").is_empty(),
		"the JSON receipts carry the history"
	);
}

use std::path::PathBuf;

use crate::Support::Editor::Fn as Editor;
