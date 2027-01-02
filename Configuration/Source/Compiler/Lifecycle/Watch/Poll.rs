//! # Compiler::Lifecycle::Watch::Poll: the dependency-free polling fallback
//!
//! ## Contract
//!
//! - `Snapshot(Root) -> Result<BBTreeMap<PathBuf, Stamp>>`: the modification
//!   time and byte length of every TypeScript file (`.ts`, `.tsx`, `.mts`,
//!   `.cts`) under `Root`, sorted by path.
//! - `Events(Previous, Next) -> Vec<Hosted::Watch::Event::Event>`: one shared watch
//!   event per created (`Kind::Create`), removed (`Kind::Remove`) or changed
//!   (`Kind::Modify`) path between two snapshots, sorted by path.
//! - `Fn(Root, Options, Interval) -> anyhow::Result<()>`: opens one shared
//!   `Scope` over `Hosted::Watch::Session::Session`, spawns a background task that
//!   snapshots at `Interval` using `Hosted::Time::Sleep::Fn`, submits the events to
//!   the shared session, and runs `Loop::Fn` over the same scope. The task
//!   stops when the scope is disposed; a rebuild failure keeps the loop
//!   listening or stops it exactly as in `Loop`.
//! - Refuses a walk or metadata failure as `Err` (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - Polling observes only modification time and byte length: a same-length
//!   rewrite that restores the original timestamp is not detected.
//! - Removed files produce `Kind::Remove` events, which `Adapter::Rebuilds` and
//!   `Loop` ignore (the watcher does not delete compiled output), matching the
//!   native watcher contract.
//! - It is a fallback, not a replacement: `Watch::Fn` uses the native `notify`
//!   watcher whenever it can be created and falls back to this helper when it
//!   cannot. Rolldown's watcher lives in the separate `rolldown_watcher` crate,
//!   which Rest does not depend on; the vendored `rolldown` crate exposes no
//!   watcher API and no watcher feature.
//! - The polling interval is a shared `Hosted::Time::Sleep::Fn`, not a bespoke
//!   timer; debounce ticks and pending work stay in `Hosted::Watch::Session::Session`
//!   and `Hosted::Debounce::Timer::Timer`.
//! - An initial snapshot failure disposes the shared scope so the loop ends
//!   instead of parking with no event producer.

/// How often the polling fallback snapshots the watched root.
pub(crate) const Interval: std::time::Duration =
	std::time::Duration::from_millis(250);

/// The observable stamp of one watched file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stamp {
	/// The file's last modification time, when the platform reports one.
	pub(crate) Modified: Option<std::time::SystemTime>,

	/// The file's byte length.
	pub(crate) Bytes: u64,
}

/// Snapshot every TypeScript file under `Root`, sorted by path.
pub(crate) fn Snapshot(Root: &Path) -> Result<BBTreeMap<PathBuf, Stamp>> {
	let mut Files: BBTreeMap<PathBuf, Stamp> = BBTreeMap::new();

	for Each in walkdir::WalkDir::new(Root).sort_by_file_name() {
		let Item = Each.map_err(|Cause| {
			anyhow!("watch poll walk {}: {Cause}", Root.display())
		})?;

		if !Item.file_type().is_file() {
			continue;
		}

		let Path = Item.path();

		if !super::Adapter::Is_TypeScript(Path) {
			continue;
		}

		let Metadata = std::fs::metadata(Path).map_err(|Cause| {
			anyhow!("watch poll metadata {}: {Cause}", Path.display())
		})?;

		Files.insert(
			Path.to_path_buf(),
			Stamp { Modified: Metadata.modified().ok(), Bytes: Metadata.len() },
		);
	}

	Ok(Files)
}

/// The events that turn `Previous` into `Next`, sorted by path.
pub(crate) fn Events(
	Previous: &BBTreeMap<PathBuf, Stamp>,

	Next: &BBTreeMap<PathBuf, Stamp>,
) -> Vec<Hosted::Watch::Event::Event> {
	let Paths: BBTreeSet<&PathBuf> =
		Previous.keys().chain(Next.keys()).collect();

	let mut Events = Vec::new();

	for Path in Paths {
		let Kind = match (Previous.get(Path), Next.get(Path)) {
			(None, Some(_)) => Hosted::Watch::Kind::Kind::Create,

			(Some(_), None) => Hosted::Watch::Kind::Kind::Remove,

			(Some(Before), Some(After)) if Before != After => {
				Hosted::Watch::Kind::Kind::Modify
			},

			_ => continue,
		};

		Events.push(Hosted::Watch::Event::Event { Path: (*Path).clone(), Kind });
	}

	Events
}

/// Watch `Root` by polling and rebuild through the shared watch loop.
///
/// # Errors
///
/// Returns the pipeline cause when the loop ends on a rebuild that cannot run.
pub(crate) async fn Fn(
	Root: PathBuf,

	Options: Configuration::Request::Compile::RequestCompileRow,

	Period: std::time::Duration,
) -> anyhow::Result<()> {
	let Scope = super::Scope::WatchScopeRow::New(super::Debounce_Options());

	let Task_Scope = Scope.clone();

	let Task_Root = Root.clone();

	let Task = Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			let mut Previous = match Snapshot(&Task_Root) {
				Ok(Each) => Each,

				Err(Cause) => {
					tracing::error!("Watch poll: {Cause}");

					Task_Scope.Dispose();

					return;
				},
			};

			let Sleep_Cancel = Hosted::Time::Scope::Scope::New();

			loop {
				Hosted::Time::Sleep::Fn(Period, &Sleep_Cancel).await;

				if Task_Scope.Is_Closed() {
					break;
				}

				let Next = match Snapshot(&Task_Root) {
					Ok(Each) => Each,

					Err(Cause) => {
						tracing::error!("Watch poll: {Cause}");

						continue;
					},
				};

				for Event in Events(&Previous, &Next) {
					let _ = Task_Scope.Submit(Event);

					if Task_Scope.Is_Closed() {
						break;
					}
				}

				if Task_Scope.Is_Closed() {
					break;
				}

				Previous = Next;
			}
		},
	)
	.expect("watch poll task requires a Tokio runtime");

	let Outcome = Loop::Fn(Scope.clone(), Options, &Actual::WatchActual).await;

	Scope.Dispose();

	Task.abort();

	Outcome
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use anyhow::{Result, anyhow};

use crate::Configuration;
use super::{Actual, Loop};

#[cfg(test)]
mod Tests {
	use std::path::Path;

	use super::{Events, Snapshot};
	use crate::Compiler::Lifecycle::Watch::Adapter;

	fn Write(Root: &Path, Relative: &str, Text: &str) {
		let At = Root.join(Relative);

		if let Some(Parent) = At.parent() {
			std::fs::create_dir_all(Parent).expect("create parent");
		}

		std::fs::write(&At, Text).expect("write fixture");
	}

	/// Only TypeScript files are snapshotted.
	#[test]
	fn snapshot_tracks_only_typescript_files() {
		let Directory = tempfile::tempdir().expect("temp dir");

		Write(Directory.path(), "a.ts", "export const A = 1;\n");

		Write(Directory.path(), "view.tsx", "export const V = <div />;\n");

		Write(Directory.path(), "notes.txt", "not watched\n");

		Write(Directory.path(), "nested/mod.mts", "export const M = 1;\n");

		Write(Directory.path(), "nested/legacy.cts", "export const C = 1;\n");

		let Snapshot = Snapshot(Directory.path()).expect("snapshot");

		let Names: Vec<String> = Snapshot
			.keys()
			.map(|Each| {
				Spatial::Path::Slash::Fn(
					&Each
						.strip_prefix(Directory.path())
						.expect("relative")
						.to_string_lossy(),
				)
			})
			.collect();

		assert_eq!(
			Names,
			vec![
				"a.ts".to_string(),
				"nested/legacy.cts".to_string(),
				"nested/mod.mts".to_string(),
				"view.tsx".to_string(),
			]
		);
	}

	/// Creates, modifications and removes become shared watch events; unchanged
	/// files produce nothing and a remove never asks for a rebuild.
	#[test]
	fn events_report_creates_modifies_and_removes() {
		let Directory = tempfile::tempdir().expect("temp dir");

		Write(Directory.path(), "changed.ts", "export const A = 1;\n");

		Write(Directory.path(), "removed.ts", "export const B = 2;\n");

		Write(Directory.path(), "same.ts", "export const S = 1;\n");

		let Before = Snapshot(Directory.path()).expect("before snapshot");

		assert!(
			Events(&Before, &Before).is_empty(),
			"unchanged snapshots produce no events"
		);

		Write(Directory.path(), "changed.ts", "export const A = 12345;\n");

		std::fs::remove_file(Directory.path().join("removed.ts"))
			.expect("remove fixture");

		Write(Directory.path(), "created.ts", "export const C = 3;\n");

		let After = Snapshot(Directory.path()).expect("after snapshot");

		let Found = Events(&Before, &After);

		assert_eq!(Found.len(), 3, "one event per changed path");

		let Rows: Vec<(String, bool, bool)> = Found
			.iter()
			.map(|Event: &Hosted::Watch::Event::Event| -> (String, bool, bool) {
				let Path = Spatial::Path::Slash::Fn(
					&Event
						.Path
						.strip_prefix(Directory.path())
						.expect("relative")
						.to_string_lossy(),
				);

				(
					Path,
					Adapter::Rebuilds(Event),
					Event.Kind == Hosted::Watch::Kind::Kind::Remove,
				)
			})
			.collect();

		assert_eq!(
			Rows,
			vec![
				("changed.ts".to_string(), true, false),
				("created.ts".to_string(), true, false),
				("removed.ts".to_string(), false, true),
			]
		);

		let Created = Found
			.iter()
			.find(|Each| Each.Path.ends_with("created.ts"))
			.expect("created event");

		assert_eq!(Created.Kind, Hosted::Watch::Kind::Kind::Create);
	}
}
