//! # Compiler::Lifecycle::Watch::Poll: the dependency-free polling fallback
//!
//! ## Contract
//!
//! - `Snapshot(Root) -> Result<BBTreeMap<PathBuf, Stamp>>`: the modification
//!   time and byte length of every TypeScript file (`.ts`, `.tsx`, `.mts`,
//!   `.cts`) under `Root`, sorted by path.
//! - `Events(Previous, Next) -> Vec<notify::Event>`: one synthetic event per
//!   created (`Create(File)`), removed (`Remove(File)`) or changed
//!   (`Modify(Data)`) path between two snapshots, sorted by path.
//! - `Fn(Root, Options, Interval) -> anyhow::Result<()>`: polls `Snapshot` at
//!   `Interval`, feeds the events through the same `Delivery` coalescing slot
//!   and `Loop` the native watcher uses, and returns the loop's result. A gone
//!   consumer ends the polling task; a rebuild failure keeps the loop listening
//!   or stops it exactly as in `Loop`.
//! - Each poll wait uses `Hosted::Time::Sleep(Period, &Cancellation)`, the
//!   shared cancellable sleep owner, so this helper adds no bespoke timer.
//! - Refuses a walk or metadata failure as `Err` (mechanism: `anyhow`).
//!
//! ## Limits
//!
//! - Polling observes only modification time and byte length: a same-length
//!   rewrite that restores the original timestamp is not detected.
//! - Removed files produce remove events, which the shared loop ignores (it
//!   does not delete compiled output), matching the native watcher contract.
//! - It is a fallback, not a replacement: `Watch::Fn` uses the native `notify`
//!   watcher whenever it can be created and falls back to this helper when it
//!   cannot. Rolldown's watcher lives in the separate `rolldown_watcher` crate,
//!   which Rest does not depend on; the vendored `rolldown` crate exposes no
//!   watcher API and no watcher feature.

/// How often the polling fallback snapshots the watched root.
pub(crate) const Interval:std::time::Duration =
	std::time::Duration::from_millis(250);

/// The observable stamp of one watched file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stamp {
	/// The file's last modification time, when the platform reports one.
	pub(crate) Modified:Option<std::time::SystemTime>,

	/// The file's byte length.
	pub(crate) Bytes:u64,
}

/// Snapshot every TypeScript file under `Root`, sorted by path.
pub(crate) fn Snapshot(Root:&Path) -> Result<BBTreeMap<PathBuf, Stamp>> {
	let mut Files:BBTreeMap<PathBuf, Stamp> = BBTreeMap::new();

	for Each in walkdir::WalkDir::new(Root).sort_by_file_name() {
		let Item = Each.map_err(|Cause| {
			anyhow!("watch poll walk {}: {Cause}", Root.display())
		})?;

		if !Item.file_type().is_file() {
			continue;
		}

		let Path = Item.path();

		if !Is_TypeScript(Path) {
			continue;
		}

		let Metadata = std::fs::metadata(Path).map_err(|Cause| {
			anyhow!("watch poll metadata {}: {Cause}", Path.display())
		})?;

		Files.insert(
			Path.to_path_buf(),
			Stamp { Modified:Metadata.modified().ok(), Bytes:Metadata.len() },
		);
	}

	Ok(Files)
}

/// The events that turn `Previous` into `Next`, sorted by path.
pub(crate) fn Events(
	Previous:&BBTreeMap<PathBuf, Stamp>,

	Next:&BBTreeMap<PathBuf, Stamp>,
) -> Vec<notify::Event> {
	let Paths:BBTreeSet<&PathBuf> =
		Previous.keys().chain(Next.keys()).collect();

	let mut Events = Vec::new();

	for Path in Paths {
		match (Previous.get(Path), Next.get(Path)) {
			(None, Some(_)) => {
				Events.push(Event_Of(
					notify::EventKind::Create(notify::event::CreateKind::File),
					Path,
				));
			},

			(Some(_), None) => {
				Events.push(Event_Of(
					notify::EventKind::Remove(notify::event::RemoveKind::File),
					Path,
				));
			},

			(Some(Before), Some(After)) if Before != After => {
				Events.push(Event_Of(
					notify::EventKind::Modify(notify::event::ModifyKind::Data(
						notify::event::DataChange::Any,
					)),
					Path,
				));
			},

			_ => {},
		}
	}

	Events
}

/// Watch `Root` by polling and rebuild through the shared watch loop.
///
/// # Errors
///
/// Returns the pipeline cause when the loop ends on a rebuild that cannot run.
pub(crate) async fn Fn(
	Root:PathBuf,

	Options:Configuration::Request::Compile::Struct,

	Period:std::time::Duration,
) -> anyhow::Result<()> {
	let (Send, Receive) = mpsc::channel(Delivery::Capacity::Const);

	let Pending = Delivery::Pending::Struct::Fn();

	let Stop = Arc::new(Notify::new());

	let Delivery = Delivery::Struct::Fn(Send, Pending.clone(), Stop.clone());

	let Task_Delivery = Delivery.clone();

	let Task_Root = Root.clone();

	let Task_Stop = Stop.clone();

	let Task = Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::Enum::Background,
		async move {
			let mut Previous = match Snapshot(&Task_Root) {
				Ok(Each) => Each,
	
				Err(Cause) => {
					tracing::error!("Watch poll: {Cause}");
	
					return;
				},
			};
	
			let Sleep_Cancel = Hosted::Time::Cancellation::New();
	
			loop {
				tokio::select! {
					_ = Task_Stop.notified() => break,
	
					_ = Hosted::Time::Sleep(Period, &Sleep_Cancel) => {},
				}
	
				if Task_Delivery.Lost() {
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
					Task_Delivery.Deliver(Ok(Event));
	
					if Task_Delivery.Lost() {
						break;
					}
				}
	
				Previous = Next;
			}
	},
	)
	.expect("watch poll task requires a Tokio runtime");

	let Outcome =
		Loop::Fn(Receive, Pending, Stop, Options, &Actual::Struct).await;

	Task.abort();

	Outcome
}

/// One synthetic event for one path.
fn Event_Of(Kind:notify::EventKind, Path:&Path) -> notify::Event {
	let mut Event = notify::Event::new(Kind);

	Event.paths = vec![Path.to_path_buf()];

	Event
}

/// Whether a path names a TypeScript source.
fn Is_TypeScript(Path:&Path) -> bool {
	Path.extension()
		.and_then(|Each| Each.to_str())
		.is_some_and(|Each| matches!(Each, "ts" | "tsx" | "mts" | "cts"))
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use anyhow::{Result, anyhow};
use tokio::sync::{Notify, mpsc};

use crate::Configuration;
use super::{Actual, Delivery, Loop};

#[cfg(test)]
mod Tests {
	use std::path::Path;

	use super::{Events, Snapshot};
	use crate::Compiler::Lifecycle::Watch::Delivery::Trigger;

	fn Write(Root:&Path, Relative:&str, Text:&str) {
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

		let Names:Vec<String> = Snapshot
			.keys()
			.map(|Each| {
				Hosted::Path::Slash::Fn(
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

	/// Creates, modifications and removes become events the shared loop's
	/// trigger understands; unchanged files produce nothing.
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

		let Rows:Vec<(String, bool, bool)> = Found
			.iter()
			.map(|Event:&notify::Event| -> (String, bool, bool) {
				let Path = Event
					.paths
					.first()
					.expect("event path")
					.strip_prefix(Directory.path())
					.expect("relative")
					.to_string_lossy()
					.replace('\\', "/");

				(
					Path,
					Trigger::Fn(Event),
					matches!(Event.kind, notify::EventKind::Remove(_)),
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

		assert_eq!(
			Trigger::Paths(
				Found
					.iter()
					.find(|Each| {
						Each.paths
							.first()
							.is_some_and(|Path| Path.ends_with("created.ts"))
					})
					.expect("created event")
			),
			vec![Directory.path().join("created.ts")],
			"a created file is rebuilt"
		);
	}
}
