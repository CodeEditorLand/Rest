//! # CLI::Run::Inspect::History::Fn: replay one file's revisions and report its timeline
//!
//! ## Contract
//!
//! - `Fn(Path, Out, Cursor, GitRoot, JSON) -> anyhow::Result<()>`: resolves the
//!   defaults, runs `Fact::Scan::History::Replay::Run::Fn` over the pinned
//!   Editor's history for the repo-relative `Path` (normalised to `/`
//!   separators), and prints one line per replayed receipt plus a summary, or
//!   with `JSON` the receipts, timeline and changes as JSON.
//! - `MUST` default `GitRoot` to `Layout::Default::Fn::Fn().Dependency` (the
//!   pinned Editor tree), `Out` to `Target/History/<slug>.jsonl` and `Cursor`
//!   to `<Out>.cursor`, where `<slug>` is `Path` with `/` -> `_` and its
//!   extension stripped (mechanism: explicit resolution before the call).
//! - `MUST` read every receipt already in `Out` when building the timeline and
//!   change points, so a resumed run reports the full history while the
//!   replayed count stays this run's (mechanism: JSONL read after `Run`).
//! - `MUST` treat `Out` (JSONL receipts) and `Cursor` (resumable record) as the
//!   verb's external contract: `Replay::Run::Fn` validates the cursor schema
//!   and refuses a malformed or unknown-revision cursor, and `Read::Fn`
//!   validates every receipt line before building the reports.
//! - `MUST` print `Receipts`, `Timeline` and `Changes` keys for `JSON` and only
//!   the human summary otherwise (mechanism: `match` on `JSON`).
//! - Refuses a `Run` or receipt-read error by returning it (mechanism:
//!   `anyhow::Result`).
//!
//! ## Limits
//!
//! - Replays one file per invocation; a multi-file replay is a caller loop.
//! - Reads the real repository with the process `git`.
//!
//! Because: the history recursor is useful from a shell without writing code,
//! and a resumable cursor makes a long replay restartable.

/// Run `History`: replay one file's revisions and report its timeline.
pub fn Fn(
	Path:&str,

	Out:Option<&str>,

	Cursor:Option<&str>,

	GitRoot:Option<&str>,

	JSON:bool,
) -> anyhow::Result<()> {

	// A repository-relative path names git entries and the receipt slug, both
	// of which are `/`-separated; a Windows shell may hand the path over with
	// `\` separators.
	let Path = Hosted::Path::Slash::Fn(Path);

	let Layout = crate::Layout::Default::Fn::Fn();

	let GitRootPath = FSPath::new(GitRoot.unwrap_or(Layout.Dependency));

	let SlugValue = Slug::Fn(&Path);

	let OutPath = match Out {
		Some(Value) => PathBuf::from(Value),

		None => PathBuf::from(format!("Target/History/{SlugValue}.jsonl")),
	};

	let CursorPath = match Cursor {
		Some(Value) => PathBuf::from(Value),

		None => {
			let mut Value = OutPath.clone().into_os_string();

			Value.push(".cursor");

			PathBuf::from(Value)
		},
	};

	let Receipts = crate::Fact::Scan::History::Replay::Run::Fn(
		GitRootPath,

		&Path,

		&OutPath,

		&CursorPath,
	)
	.map_err(|Each| anyhow::anyhow!("{Each}"))?;

	let Total =
		crate::Fact::Scan::History::Git::Revisions::Fn(GitRootPath, &Path)
			.map_err(|Each| anyhow::anyhow!("{Each}"))?
			.len();

	let All = Read::Fn(&OutPath)?;

	let Timeline = crate::Fact::Scan::History::Report::Timeline::Fn(&All);

	let Changes = crate::Fact::Scan::History::Report::Changes::Fn(&All);

	if JSON {
		println!(
			"{}",

			serde_json::to_string_pretty(&serde_json::json!({
				"Changes": &Changes,
				"Receipts": &All,
				"Timeline": &Timeline,
			}))
			.map_err(|Each| anyhow::anyhow!("json: {Each}"))?
		);

		return Ok(());
	}

	for Each in &Receipts {
		println!(
			"{} {} scanned={} services={} channels={} commands={} schemas={} digest={}",

			Short::Fn(&Each.Rev, 8),

			Each.Date,

			Each.Scanned,

			Each.Services,

			Each.Channels,

			Each.Commands,

			Each.Schemas,

			Short::Fn(&Each.Digest, 12),
		);
	}

	println!("replayed={} total={}", Receipts.len(), Total);

	println!("timeline={}", Timeline.len());

	for Row in &Timeline {
		println!(
			"  {} first={} {} last={} {}",

			Row.ID,

			Short::Fn(&Row.First_Rev, 8),

			Row.First_Date,

			Short::Fn(&Row.Last_Rev, 8),

			Row.Last_Date,
		);
	}

	println!("changes={}", Changes.len());

	for Each in &Changes {
		println!(
			"  {} {} added={} removed={}",

			Short::Fn(&Each.Rev, 8),

			Each.Date,

			Each.Added.len(),

			Each.Removed.len(),
		);
	}

	println!("out={} cursor={}", OutPath.display(), CursorPath.display());

	Ok(())
}

use std::path::{Path as FSPath, PathBuf};

use super::{Read, Short, Slug};
