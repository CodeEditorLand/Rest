//! # Compiler::Lifecycle::Watch::Delivery::Trigger: whether the loop would rebuild
//!
//! ## Contract
//!
//! - `Fn(<Event>) -> bool`: true for a create, a data modification or a rename
//!   whose paths include a TypeScript file (`.ts`, `.tsx`, `.mts` or `.cts`).
//! - `Paths(<Event>) -> Vec<PathBuf>`: the TypeScript paths the loop rebuilds
//!   for one event, in event order. A create or rename path is returned only
//!   when it is a file on disk: a rename event names both the old and the new
//!   path, and only the new one exists to compile.
//!
//! ## Limits
//!
//! - A remove is not a trigger: the watcher does not delete compiled output.
//! - A non-TypeScript path is not a trigger.

/// Whether the loop would rebuild for this event: a create, a data
/// modification or a rename whose paths include a TypeScript file (`.ts`,
/// `.tsx`, `.mts` or `.cts`).
pub(crate) fn Fn(Event:&notify::Event) -> bool {

	Kind(&Event.kind) && Event.paths.iter().any(|Path| Is_TypeScript(Path))
}

/// The TypeScript paths one event asks the loop to rebuild.
pub(crate) fn Paths(Event:&notify::Event) -> Vec<PathBuf> {

	if !Kind(&Event.kind) {
		return Vec::new();
	}

	// A create or rename event can carry a path that is gone (the old name of
	// a rename); only an existing file can be compiled.
	let Existing = matches!(
		&Event.kind,

		notify::EventKind::Create(_)
			| notify::EventKind::Modify(notify::event::ModifyKind::Name(_))
	);

	Event
		.paths
		.iter()
		.filter(|Path| Is_TypeScript(Path.as_path()))
		.filter(|Path| !Existing || Path.is_file())
		.cloned()
		.collect()
}

/// Whether an event kind can ask for a rebuild.
fn Kind(Kind:&notify::EventKind) -> bool {

	matches!(
		Kind,

		notify::EventKind::Create(_)
			| notify::EventKind::Modify(notify::event::ModifyKind::Data(_))
			| notify::EventKind::Modify(notify::event::ModifyKind::Name(_))
	)
}

/// Whether a path names a TypeScript source.
fn Is_TypeScript(Path:&Path) -> bool {

	Path.extension()
		.and_then(|Each| Each.to_str())
		.is_some_and(|Each| matches!(Each, "ts" | "tsx" | "mts" | "cts"))
}

use std::path::{Path, PathBuf};
