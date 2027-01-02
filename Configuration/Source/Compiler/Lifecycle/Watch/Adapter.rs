//! # Compiler::Lifecycle::Watch::Adapter: the notify backend adapter
//!
//! ## Contract
//!
//! - `Events(&notify::Event) -> Vec<Hosted::Watch::Event::Event>`: maps one raw notify
//!   event to the shared watch vocabulary: `Create` -> `Kind::Create`,
//!   `Modify(Data)` -> `Kind::Modify`, `Modify(Name)` -> `Kind::Rename`,
//!   `Remove` -> `Kind::Remove`, one `Hosted::Watch::Event::Event` per TypeScript path
//!   (`.ts`, `.tsx`, `.mts`, `.cts`); every other event kind is ignored.
//! - `Rebuilds(&Hosted::Watch::Event::Event) -> bool`: whether the loop rebuilds the
//!   path: a `Create`, `Modify` or `Rename` TypeScript event; a `Create` or
//!   `Rename` path must be an existing file (the old name of a rename is
//!   skipped), while a `Remove` or non-TypeScript path never rebuilds.
//! - `Is_TypeScript(&Path) -> bool`: the one TypeScript extension predicate.
//! - `MUST NOT` own pending work, coalescing, timers or a rebuild loop: the
//!   shared `Hosted::Watch::Session::Session` and `Hosted::Debounce::Timer::Timer` own those.
//!
//! ## Limits
//!
//! - Maps only the notify event kinds the compiler watcher acts on; access and
//!   other metadata events are dropped before reaching the session.
//! - Paths are mapped one event per path; per-path coalescing happens in
//!   `Hosted::Watch::Session::Session`, not here.

/// Whether a path names a TypeScript source.
pub(crate) fn Is_TypeScript(Path: &std::path::Path) -> bool {
	Path.extension()
		.and_then(|Each| Each.to_str())
		.is_some_and(|Each| matches!(Each, "ts" | "tsx" | "mts" | "cts"))
}

/// Map one raw notify event to shared watch events.
pub(crate) fn Events(Event: &notify::Event) -> Vec<Hosted::Watch::Event::Event> {
	let Some(Kind) = Kind_Of(&Event.kind) else {
		return Vec::new();
	};

	Event
		.paths
		.iter()
		.filter(|Path| Is_TypeScript(Path.as_path()))
		.map(|Path| Hosted::Watch::Event::Event { Path: Path.clone(), Kind })
		.collect()
}

/// Whether the loop rebuilds for one shared watch event.
pub(crate) fn Rebuilds(Event: &Hosted::Watch::Event::Event) -> bool {
	if !Is_TypeScript(&Event.Path) {
		return false;
	}

	match Event.Kind {
		Hosted::Watch::Kind::Kind::Create | Hosted::Watch::Kind::Kind::Rename => {
			Event.Path.is_file()
		},

		Hosted::Watch::Kind::Kind::Modify => true,

		Hosted::Watch::Kind::Kind::Remove => false,
	}
}

/// The shared kind for one notify event kind, or `None` when the compiler
/// watcher ignores it.
fn Kind_Of(Kind: &notify::EventKind) -> Option<Hosted::Watch::Kind::Kind> {
	match Kind {
		notify::EventKind::Create(_) => Some(Hosted::Watch::Kind::Kind::Create),

		notify::EventKind::Modify(notify::event::ModifyKind::Data(_)) => {
			Some(Hosted::Watch::Kind::Kind::Modify)
		},

		notify::EventKind::Modify(notify::event::ModifyKind::Name(_)) => {
			Some(Hosted::Watch::Kind::Kind::Rename)
		},

		notify::EventKind::Remove(_) => Some(Hosted::Watch::Kind::Kind::Remove),

		_ => None,
	}
}

#[cfg(test)]
mod Tests {
	use std::path::PathBuf;

	use Hosted::Watch::Kind::Kind;

	use super::{Events, Rebuilds};

	fn Event(Kind: notify::EventKind, Paths: &[&str]) -> notify::Event {
		let mut Event = notify::Event::new(Kind);

		Event.paths = Paths.iter().map(|Each| PathBuf::from(*Each)).collect();

		Event
	}

	/// A create, a data modification, a rename and a remove map to the shared
	/// kind for each TypeScript path; untyped and non-TypeScript events do not.
	#[test]
	fn Create_Modify_Rename_And_Remove_Map_To_Shared_Events() {
		let Created = Event(
			notify::EventKind::Create(notify::event::CreateKind::File),
			&["New.ts"],
		);

		let Created_Events = Events(&Created);

		assert_eq!(Created_Events.len(), 1);

		assert_eq!(Created_Events[0].Kind, Kind::Create);

		let Modified = Event(
			notify::EventKind::Modify(notify::event::ModifyKind::Data(
				notify::event::DataChange::Any,
			)),
			&["Changed.tsx"],
		);

		assert_eq!(Events(&Modified)[0].Kind, Kind::Modify);

		let Renamed = Event(
			notify::EventKind::Modify(notify::event::ModifyKind::Name(
				notify::event::RenameMode::Both,
			)),
			&["Old.ts", "New.mts"],
		);

		let Renamed_Events = Events(&Renamed);

		assert_eq!(Renamed_Events.len(), 2);

		assert!(Renamed_Events.iter().all(|Each| Each.Kind == Kind::Rename));

		let Removed = Event(
			notify::EventKind::Remove(notify::event::RemoveKind::File),
			&["Gone.cts"],
		);

		assert_eq!(Events(&Removed)[0].Kind, Kind::Remove);

		let Untyped = Event(notify::EventKind::Any, &["A.ts"]);

		assert!(Events(&Untyped).is_empty());

		let Non_TypeScript = Event(
			notify::EventKind::Create(notify::event::CreateKind::File),
			&["notes.txt", "New.ts"],
		);

		let Mapped = Events(&Non_TypeScript);

		assert_eq!(Mapped.len(), 1);

		assert_eq!(Mapped[0].Path, PathBuf::from("New.ts"));
	}

	/// Only an existing create/rename or a data modification of a TypeScript
	/// path rebuilds; a remove and a non-TypeScript path never do.
	#[test]
	fn Rebuilds_Only_Existing_Create_Rename_And_Modified_Typescript() {
		let Directory = tempfile::tempdir().expect("temp dir");

		let Existing = Directory.path().join("New.ts");

		std::fs::write(&Existing, "export const Value = 1;\n")
			.expect("write file");

		assert!(Rebuilds(&Hosted::Watch::Event::Event {
			Path: Existing.clone(),
			Kind: Kind::Create,
		}));

		assert!(Rebuilds(&Hosted::Watch::Event::Event {
			Path: Existing.clone(),
			Kind: Kind::Rename,
		}));

		assert!(!Rebuilds(&Hosted::Watch::Event::Event {
			Path: Directory.path().join("Gone.ts"),
			Kind: Kind::Create,
		}));

		assert!(!Rebuilds(&Hosted::Watch::Event::Event {
			Path: Existing.clone(),
			Kind: Kind::Remove,
		}));

		assert!(Rebuilds(&Hosted::Watch::Event::Event {
			Path: Existing,
			Kind: Kind::Modify,
		}));

		assert!(!Rebuilds(&Hosted::Watch::Event::Event {
			Path: Directory.path().join("notes.txt"),
			Kind: Kind::Modify,
		}));
	}
}
