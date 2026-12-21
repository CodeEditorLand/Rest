//! # Fact::Scan::History: replayable history recursor over the pinned source
//!
//! ## Contract
//!
//! - `Revisions(GitRoot, Path) -> Result<Vec<Revision>, String>`: `git log
//!   --format=%H|%aI -- <Path>` in `GitRoot`, newest first, `(Rev, Date)`.
//! - `Blob(GitRoot, Path, Rev) -> Result<(String, String), String>`: `git show
//!   <Rev>:<Path>` → blob text and its SHA-256.
//! - `Replay(GitRoot, Path, Rev, Date) -> Result<Receipt, String>`: replays one
//!   revision through the same `Scan::Collect::Fn` the current-tree pass uses
//!   (default kinds, empty enum table) and returns the receipt
//!   `{ Rev, Date, Blob, Digest, Scanned, Skipped, Services, Channels,
//!   Commands, Schemas, Ids }`; `Digest` is the SHA-256 of the sorted
//!   `kind|id` list.
//! - `Run(GitRoot, Path, Out, Cursor) -> Result<Vec<Receipt>, String>`: replays
//!   every revision (resuming after the cursor's last `Rev`), memoises by blob
//!   SHA-256 so an unchanged blob is not re-collected, appends one JSON line
//!   per revision to `Out` and writes the cursor after each revision.
//! - `Timeline(Receipts) -> Vec<Timeline_Row>`: per `kind|id` first/last seen
//!   revision and date, oldest-first.
//! - `Changes(Receipts) -> Vec<Change>`: per revision the ids added and
//!   removed relative to the previous revision (oldest-first).
//! - Refuses a git failure with the command's stderr.
//!
//! ## Limits
//!
//! - Uses the process `git`; the repository must be a real clone with history
//!   (a shallow checkout yields no revisions for older commits).
//! - Replays one file at a time; a multi-file replay is a caller loop.
//! - The blob is decoded as UTF-8 with lossy replacement.
//!
//! Because: a fact set is a point in time; the history recursor replays the
//! same collector over every revision so additions and removals are measured
//! instead of assumed.

use std::io::Write as _;
use std::path::Path;
use std::process::Command;

use bbtree::unsync::BBTreeMap;

/// One git revision of a file.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Revision {
	/// The commit hash.
	pub Rev:String,

	/// The author date (`%aI`).
	pub Date:String,
}

/// One replayed revision's receipt.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Receipt {
	/// The commit hash.
	pub Rev:String,

	/// The author date (`%aI`).
	pub Date:String,

	/// The blob's SHA-256.
	pub Blob:String,

	/// The SHA-256 of the sorted `kind|id` list.
	pub Digest:String,

	/// Files scanned (1 when the blob parsed).
	pub Scanned:usize,

	/// Files skipped (1 when the blob did not parse).
	pub Skipped:usize,

	/// Service rows.
	pub Services:usize,

	/// Channel rows.
	pub Channels:usize,

	/// Command rows.
	pub Commands:usize,

	/// Schema rows.
	pub Schemas:usize,

	/// The sorted `kind|id` list.
	pub Ids:Vec<String>,
}

/// One `kind|id` row of the timeline.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Timeline_Row {
	/// `channel`, `command`, `service`, ... (the prefix before `|`).
	pub Kind:String,

	/// The `kind|id` key.
	pub ID:String,

	/// The newest revision that carried the id.
	pub First_Rev:String,

	/// The date of `First_Rev`.
	pub First_Date:String,

	/// The oldest revision that carried the id.
	pub Last_Rev:String,

	/// The date of `Last_Rev`.
	pub Last_Date:String,
}

/// One revision's additions and removals relative to the previous revision.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Change {
	/// The commit hash.
	pub Rev:String,

	/// The author date.
	pub Date:String,

	/// Ids present here and absent in the previous (older) revision.
	pub Added:Vec<String>,

	/// Ids present in the previous (older) revision and absent here.
	pub Removed:Vec<String>,
}

/// Revisions of `Path` in `GitRoot`, newest first.
pub fn Revisions(
	GitRoot:&Path,

	Path:&str,
) -> Result<Vec<Revision>, String> {
	let Out = Command::new("git")
		.args(["log", "--format=%H|%aI", "--", Path])
		.current_dir(GitRoot)
		.output()
		.map_err(|Each| format!("git log: {Each}"))?;

	if !Out.status.success() {
		return Err(format!(
			"git log {Path} failed: {}",
			String::from_utf8_lossy(&Out.stderr).trim()
		));
	}

	Ok(String::from_utf8_lossy(&Out.stdout)
		.lines()
		.filter(|Line| !Line.trim().is_empty())
		.filter_map(|Line| {
			let (Rev, Date) = Line.split_once('|')?;

			Some(Revision {
				Rev:Rev.to_string(),

				Date:Date.to_string(),
			})
		})
		.collect())
}

/// The blob text of `Path` at `Rev` and its SHA-256.
pub fn Blob(
	GitRoot:&Path,

	Path:&str,

	Rev:&str,
) -> Result<(String, String), String> {
	let Out = Command::new("git")
		.args(["show", &format!("{Rev}:{Path}")])
		.current_dir(GitRoot)
		.output()
		.map_err(|Each| format!("git show: {Each}"))?;

	if !Out.status.success() {
		return Err(format!(
			"git show {Rev}:{Path} failed: {}",
			String::from_utf8_lossy(&Out.stderr).trim()
		));
	}

	let Text = String::from_utf8_lossy(&Out.stdout).into_owned();

	let Blob = Projective::File::Digest_Of(&Text);

	Ok((Text, Blob))
}

/// Replay one blob text through the same collector the current-tree pass uses.
pub fn Replay_Text(
	Path:&str,

	Rev:&str,

	Date:&str,

	Text:&str,

	Blob:&str,
) -> Receipt {
	let Kinds = crate::Fact::Kinds::Defaults();

	let Enums = BBTreeMap::new();

	let Part = crate::Fact::Scan::Collect::Fn(
		Path::new(Path),
		Path,
		Some(Text),
		&Kinds,
		&Enums,
	);

	let mut Ids:Vec<String> = Vec::new();

	for Each in &Part.Services {
		Ids.push(format!("service|{}", Each.ID));
	}

	for Each in &Part.Channels {
		Ids.push(format!("channel|{}", Each.ID));
	}

	for Each in &Part.Commands {
		Ids.push(format!("command|{}", Each.ID));
	}

	for Each in &Part.Schemas {
		Ids.push(format!("schema|{}", Each.Name));
	}

	Ids.sort();

	Ids.dedup();

	let Digest = Projective::File::Digest_Of(&Ids.join("\n"));

	Receipt {
		Rev:Rev.to_string(),

		Date:Date.to_string(),

		Blob:Blob.to_string(),

		Digest,

		Scanned:Part.Scanned,

		Skipped:Part.Skipped,

		Services:Part.Services.len(),

		Channels:Part.Channels.len(),

		Commands:Part.Commands.len(),

		Schemas:Part.Schemas.len(),

		Ids,
	}
}

/// Replay one revision of `Path`.
pub fn Replay(
	GitRoot:&Path,

	Path:&str,

	Rev:&str,

	Date:&str,
) -> Result<Receipt, String> {
	let (Text, Blob) = Blob(GitRoot, Path, Rev)?;

	Ok(Replay_Text(Path, Rev, Date, &Text, &Blob))
}

/// Replay every revision of `Path` (resuming after the cursor's last `Rev`),
/// memoised by blob SHA-256; appends one JSON receipt per revision to `Out`
/// and writes the cursor after each revision.
pub fn Run(
	GitRoot:&Path,

	Path:&str,

	Out:&Path,

	Cursor:&Path,
) -> Result<Vec<Receipt>, String> {
	let Revisions = Revisions(GitRoot, Path)?;

	let Resumed:Option<String> = std::fs::read_to_string(Cursor)
		.ok()
		.and_then(|Text| serde_json::from_str::<serde_json::Value>(&Text).ok())
		.and_then(|Value| {
			Value
				.get("Rev")
				.and_then(|Each| Each.as_str())
				.map(str::to_string)
		});

	let mut Memo:BBTreeMap<String, Receipt> = BBTreeMap::new();

	let mut Receipts:Vec<Receipt> = Vec::new();

	let mut Started = Resumed.is_none();

	if let Some(Dir) = Out.parent() {
		let _ = std::fs::create_dir_all(Dir);
	}

	if let Some(Dir) = Cursor.parent() {
		let _ = std::fs::create_dir_all(Dir);
	}

	for Each in Revisions {
		if !Started {
			if Some(&Each.Rev) == Resumed.as_ref() {
				Started = true;
			}

			continue;
		}

		let (Text, Blob) = Blob(GitRoot, Path, &Each.Rev)?;

		let Receipt = match Memo.get(&Blob) {
			Some(Seen) => {
				let mut Copy = Seen.clone();

				Copy.Rev = Each.Rev.clone();

				Copy.Date = Each.Date.clone();

				Copy
			},

			None => {
				let R =
					Replay_Text(Path, &Each.Rev, &Each.Date, &Text, &Blob);

				Memo.insert(Blob.clone(), R.clone());

				R
			},
		};

		let mut Line = serde_json::to_string(&Receipt)
			.map_err(|Each| format!("receipt json: {Each}"))?;

		Line.push('\n');

		std::fs::OpenOptions::new()
			.create(true)
			.append(true)
			.open(Out)
			.map_err(|Each| format!("receipt open: {Each}"))?
			.write_all(Line.as_bytes())
			.map_err(|Each| format!("receipt write: {Each}"))?;

		std::fs::write(
			Cursor,
			serde_json::json!({
				"Rev":Each.Rev,
				"Date":Each.Date,
				"Blob":Blob,
			})
			.to_string(),
		)
		.map_err(|Each| format!("cursor write: {Each}"))?;

		Receipts.push(Receipt);
	}

	Ok(Receipts)
}

/// Per `kind|id` first/last seen revision and date, oldest-first.
pub fn Timeline(Receipts:&[Receipt]) -> Vec<Timeline_Row> {
	let mut Order:Vec<&Receipt> = Receipts.iter().collect();

	Order.sort_by(|Left, Right| Left.Date.cmp(&Right.Date));

	let mut Seen:BBTreeMap<String, Timeline_Row> = BBTreeMap::new();

	for Each in &Order {
		for Id in &Each.Ids {
			let Kind = Id.split('|').next().unwrap_or("").to_string();

			Seen.entry(Id.clone())
				.and_modify(|Row| {
					Row.Last_Rev = Each.Rev.clone();

					Row.Last_Date = Each.Date.clone();
				})
				.or_insert_with(|| Timeline_Row {
					Kind,

					ID:Id.clone(),

					First_Rev:Each.Rev.clone(),

					First_Date:Each.Date.clone(),

					Last_Rev:Each.Rev.clone(),

					Last_Date:Each.Date.clone(),
				});
		}
	}

	Seen.into_values().collect()
}

/// Per revision the ids added and removed relative to the previous (older)
/// revision, oldest-first.
pub fn Changes(Receipts:&[Receipt]) -> Vec<Change> {
	let mut Order:Vec<&Receipt> = Receipts.iter().collect();

	Order.sort_by(|Left, Right| Left.Date.cmp(&Right.Date));

	let mut Out:Vec<Change> = Vec::new();

	let mut Previous:Option<&Receipt> = None;

	for Each in Order {
		let (Added, Removed) = match Previous {
			None => (Each.Ids.clone(), Vec::new()),

			Some(Before) => {
				let Added:Vec<String> = Each
					.Ids
					.iter()
					.filter(|Id| !Before.Ids.contains(Id))
					.cloned()
					.collect();

				let Removed:Vec<String> = Before
					.Ids
					.iter()
					.filter(|Id| !Each.Ids.contains(Id))
					.cloned()
					.collect();

				(Added, Removed)
			},
		};

		Out.push(Change {
			Rev:Each.Rev.clone(),

			Date:Each.Date.clone(),

			Added,

			Removed,
		});

		Previous = Some(Each);
	}

	Out
}
