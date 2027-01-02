//! # Fact::Scan::History::Run: replay every revision with a cursor and a memo
//!
//! ## Contract
//!
//! - `Fn(<GitRoot>, <Path>, <Out>, <Cursor>) ->
//!   Result<Vec<Receipt::ContractReceipt>, String>`: replays every revision of
//!   `<Path>` (resuming after the cursor's last `Rev`), memoises by blob
//!   SHA-256 so an unchanged blob is not re-collected, appends one JSON line
//!   per revision to `<Out>` and writes `<Cursor>` after each revision.
//! - `Out` is the external JSONL receipt report of the `Rest History` CLI verb
//!   (default `Target/History/<slug>.jsonl`): one typed
//!   `Receipt::ContractReceipt` line per revision, read back and validated by
//!   `CLI::Run::Inspect::History::Read::Fn`; `Cursor` is the external resume
//!   document (default `<Out>.cursor`) owned by
//!   `Contract::Cursor::ContractCursor`.
//! - `MUST` read a missing cursor as "start from the first revision" and refuse
//!   an unreadable, malformed, empty-field or foreign-field cursor, or one
//!   whose `Rev` is not in `<Path>`'s history, with `Err` (mechanism:
//!   `Contract::Cursor::Validate` plus the history membership check), so a bad
//!   cursor never silently replays duplicates or nothing.
//! - `MUST` append the receipt line before rewriting the cursor through
//!   `Hosted::File::Writes::WriteChanged::Fn` (unique temporary sibling plus rename;
//!   identical bytes are left untouched) so the cursor is the single commit
//!   point and is never advanced past a failed receipt write (mechanism:
//!   ordered append, then atomic `WriteChanged`).
//! - `Out`/`Cursor` stay the validated external JSON contract rather than
//!   `Store::Derived` or `Hosted::Cache::Manager` entries because the CLI
//!   exposes both paths as user-chosen artifacts: the report is read by callers
//!   and the cursor is one resume record, not a keyed cache.
//! - Refuses a git, JSON or file write failure with `Err` (mechanism:
//!   `Result`/`?`).
//!
//! ## Limits
//!
//! - Replays one file at a time; a multi-file replay is a caller loop.
//! - A memo hit still rewrites the receipt line and the cursor for the new
//!   revision.
//! - The receipt append and cursor rewrite are two files, not one transaction:
//!   a crash between them leaves the receipt line ahead of the cursor, so the
//!   next run appends that revision again (at-least-once receipt lines; the
//!   cursor never skips a revision).

/// Replay every revision of `Path` (resuming after the cursor's last `Rev`),
/// memoised by blob SHA-256; appends one JSON receipt per revision to `Out`
/// and writes the cursor after each revision.
pub fn Fn(
	GitRoot: &Path,

	Path: &str,

	Out: &Path,

	Cursor: &Path,
) -> Result<Vec<super::super::Contract::Receipt::ContractReceipt>, String> {
	let Revisions = super::super::Git::Revisions::Fn(GitRoot, Path)?;

	let Resumed: Option<super::super::Contract::Cursor::ContractCursor> =
		match std::fs::File::open(Cursor) {
			Ok(File) => {
				let Record = serde_json::from_reader::<
					_,
					super::super::Contract::Cursor::ContractCursor,
				>(std::io::BufReader::new(File))
				.map_err(|Each| {
					format!("cursor parse {}: {Each}", Cursor.display())
				})?;

				Record.Validate().map_err(|Each| {
					format!("cursor {}: {Each}", Cursor.display())
				})?;

				Some(Record)
			},

			Err(Each) if Each.kind() == std::io::ErrorKind::NotFound => None,

			Err(Each) => {
				return Err(format!(
					"cursor read {}: {Each}",
					Cursor.display()
				));
			},
		};

	if let Some(Record) = &Resumed {
		if !Revisions.iter().any(|Each| Each.Rev == Record.Rev) {
			return Err(format!(
				"cursor revision {} is not in the history of {Path}",
				Record.Rev
			));
		}
	}

	let mut Memo: BBTreeMap<
		String,
		super::super::Contract::Receipt::ContractReceipt,
	> = BBTreeMap::new();

	let mut Receipts: Vec<super::super::Contract::Receipt::ContractReceipt> =
		Vec::new();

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
			if Resumed.as_ref().is_some_and(|Record| Record.Rev == Each.Rev) {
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

		let Record = super::super::Contract::Cursor::ContractCursor {
			Blob,

			Date: Each.Date.clone(),

			Rev: Each.Rev.clone(),
		};

		let Record_Text =
			R!((serde_json::to_string(&Record)) |> Context("cursor json"))?;

		Hosted::File::Writes::WriteChanged::Fn(Cursor, &Record_Text)
			.map_err(|Each| format!("cursor write: {Each}"))?;

		let _ = Hosted::Scan::Cache::Invalidate_Any(Cursor);

		Receipts.push(Receipt);
	}

	Ok(Receipts)
}

use std::{io::Write as _, path::Path};

use bbtree::unsync::BBTreeMap;
