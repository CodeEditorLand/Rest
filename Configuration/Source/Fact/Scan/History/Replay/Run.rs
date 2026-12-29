//! # Fact::Scan::History::Run: replay every revision with a cursor and a memo
//!
//! ## Contract
//!
//! - `Fn(<GitRoot>, <Path>, <Out>, <Cursor>) -> Result<Vec<Receipt::Struct>,
//!   String>`: replays every revision of `<Path>` (resuming after the cursor's
//!   last `Rev`), memoises by blob SHA-256 so an unchanged blob is not
//!   re-collected, appends one JSON line per revision to `<Out>` and writes
//!   `<Cursor>` after each revision.
//! - Refuses a git, JSON or file write failure with `Err` (mechanism:
//!   `Result`/`?`).
//!
//! ## Limits
//!
//! - Replays one file at a time; a multi-file replay is a caller loop.
//! - A memo hit still rewrites the receipt line and the cursor for the new
//!   revision.

/// Replay every revision of `Path` (resuming after the cursor's last `Rev`),
/// memoised by blob SHA-256; appends one JSON receipt per revision to `Out`
/// and writes the cursor after each revision.
pub fn Fn(
	GitRoot:&Path,

	Path:&str,

	Out:&Path,

	Cursor:&Path,
) -> Result<Vec<super::super::Contract::Receipt::Struct>, String> {
	let Revisions = super::super::Git::Revisions::Fn(GitRoot, Path)?;

	let Resumed:Option<String> = std::fs::read_to_string(Cursor)
		.ok()
		.and_then(|Text| serde_json::from_str::<serde_json::Value>(&Text).ok())
		.and_then(
			|Value| R!(Value |> Key("Rev") |> Texted |> Map(str::to_string)),
		);

	let mut Memo:BBTreeMap<String, super::super::Contract::Receipt::Struct> =
		BBTreeMap::new();

	let mut Receipts:Vec<super::super::Contract::Receipt::Struct> = Vec::new();

	let mut Started = Resumed.is_none();

	if let Some(Dir) = Out.parent() {
		if !Dir.as_os_str().is_empty() {
			std::fs::create_dir_all(Dir).map_err(|Error| {
				format!("create directory {}: {Error}", Dir.display())
			})?;
		}
	}

	if let Some(Dir) = Cursor.parent() {
		if !Dir.as_os_str().is_empty() {
			std::fs::create_dir_all(Dir).map_err(|Error| {
				format!("create directory {}: {Error}", Dir.display())
			})?;
		}
	}

	for Each in Revisions {
		if !Started {
			if Some(&Each.Rev) == Resumed.as_ref() {
				Started = true;
			}

			continue;
		}

		let (Text, Blob) =
			super::super::Git::Blob::Fn(GitRoot, Path, &Each.Rev)?;

		let Receipt = match Memo.get(&Blob) {
			Some(Seen) => {
				let mut Copy = Seen.clone();

				Copy.Rev = Each.Rev.clone();

				Copy.Date = Each.Date.clone();

				Copy
			},

			None => {
				let R = super::ReplayText::Fn(
					Path, &Each.Rev, &Each.Date, &Text, &Blob,
				);

				Memo.insert(Blob.clone(), R.clone());

				R
			},
		};

		let mut Line =
			R!((serde_json::to_string(&Receipt)) |> Context("receipt json"))?;

		Line.push('\n');

		R!((std::fs::OpenOptions::new()
			.create(true)
			.append(true)
			.open(Out)) |> Context("receipt open"))?
		.write_all(Line.as_bytes())
		.map_err(|Each| format!("receipt write: {Each}"))?;

		Hosted::File::WriteChanged::Fn(
			Cursor,

			&serde_json::json!({
				"Blob":Blob,
				"Date":Each.Date,
				"Rev":Each.Rev,
			})
			.to_string(),
		)
		.map_err(|Each| format!("cursor write: {Each}"))?;

		Receipts.push(Receipt);
	}

	Ok(Receipts)
}

use std::{io::Write as _, path::Path};

use bbtree::unsync::BBTreeMap;
