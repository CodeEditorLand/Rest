//! # CLI::Run::History: the `History` verb
//!
//! ## Contract
//!
//! - `Fn(Path, Out, Cursor, GitRoot, Json) -> anyhow::Result<()>`: resolves the
//!   defaults, runs `Fact::Scan::History::Run::Fn` over the pinned Editor's
//!   history for the repo-relative `Path` (normalised to `/` separators), and
//!   prints one line per replayed receipt plus a summary, or with `Json` the
//!   receipts, timeline and changes as JSON.
//! - `MUST` default `GitRoot` to `Layout::Default::Fn().Dependency` (the pinned
//!   Editor tree), `Out` to `Target/History/<slug>.jsonl` and `Cursor` to
//!   `<Out>.cursor`, where `<slug>` is `Path` with `/` -> `_` and its extension
//!   stripped (mechanism: explicit resolution before the call).
//! - `MUST` read every receipt already in `Out` when building the timeline and
//!   change points, so a resumed run reports the full history while the
//!   replayed count stays this run's (mechanism: JSONL read after `Run`).
//! - `MUST` print `Receipts`, `Timeline` and `Changes` keys for `Json` and only
//!   the human summary otherwise (mechanism: `match` on `Json`).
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

use std::path::{Path as FsPath, PathBuf};

/// The filename slug of a repo-relative path: `/` -> `_`, extension stripped.
fn Slug(Path:&str) -> String {
	let Normalized = Path.trim_start_matches("./");

	let Stem = match Normalized.rsplit_once('.') {
		Some((Before, After)) if !After.contains('/') => Before,

		_ => Normalized,
	};

	Stem.replace('/', "_")
}

/// The first `Count` bytes of a hex string, or the whole string when shorter.
fn Short(Text:&str, Count:usize) -> &str { Text.get(..Count).unwrap_or(Text) }

/// Read every JSONL receipt already written to `Out`.
fn Read(
	Out:&FsPath,
) -> anyhow::Result<Vec<crate::Fact::Scan::History::Receipt::Struct>> {
	let Text = std::fs::read_to_string(Out).map_err(|Each| {
		anyhow::anyhow!("receipt read {}: {Each}", Out.display())
	})?;

	let mut Rows = Vec::new();

	for Line in Text.lines() {
		let Line = Line.trim();

		if Line.is_empty() {
			continue;
		}

		Rows.push(
			serde_json::from_str::<crate::Fact::Scan::History::Receipt::Struct>(Line)
				.map_err(|Each| anyhow::anyhow!("receipt parse: {Each}"))?,
		);
	}

	Ok(Rows)
}

/// Run `History`: replay one file's revisions and report its timeline.
pub fn Fn(
	Path:&str,

	Out:Option<&str>,

	Cursor:Option<&str>,

	GitRoot:Option<&str>,

	Json:bool,
) -> anyhow::Result<()> {
	// A repository-relative path names git entries and the receipt slug, both
	// of which are `/`-separated; a Windows shell may hand the path over with
	// `\` separators.
	let Path = Path.replace('\\', "/");

	let Layout = crate::Layout::Default::Fn();

	let GitRootPath = FsPath::new(GitRoot.unwrap_or(Layout.Dependency));

	let SlugValue = Slug(&Path);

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

	let Receipts = crate::Fact::Scan::History::Run::Fn(
		GitRootPath,
		&Path,
		&OutPath,
		&CursorPath,
	)
	.map_err(|Each| anyhow::anyhow!("{Each}"))?;

	let Total = crate::Fact::Scan::History::Revisions::Fn(GitRootPath, &Path)
		.map_err(|Each| anyhow::anyhow!("{Each}"))?
		.len();

	let All = Read(&OutPath)?;

	let Timeline = crate::Fact::Scan::History::Timeline::Fn(&All);

	let Changes = crate::Fact::Scan::History::Changes::Fn(&All);

	if Json {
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
			Short(&Each.Rev, 8),
			Each.Date,
			Each.Scanned,
			Each.Services,
			Each.Channels,
			Each.Commands,
			Each.Schemas,
			Short(&Each.Digest, 12),
		);
	}

	println!("replayed={} total={}", Receipts.len(), Total);

	println!("timeline={}", Timeline.len());

	for Row in &Timeline {
		println!(
			"  {} first={} {} last={} {}",
			Row.ID,
			Short(&Row.First_Rev, 8),
			Row.First_Date,
			Short(&Row.Last_Rev, 8),
			Row.Last_Date,
		);
	}

	println!("changes={}", Changes.len());

	for Each in &Changes {
		println!(
			"  {} {} added={} removed={}",
			Short(&Each.Rev, 8),
			Each.Date,
			Each.Added.len(),
			Each.Removed.len(),
		);
	}

	println!("out={} cursor={}", OutPath.display(), CursorPath.display());

	Ok(())
}
