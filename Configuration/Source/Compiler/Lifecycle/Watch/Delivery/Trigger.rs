//! # Compiler::Lifecycle::Watch::Delivery::Trigger: whether the loop would rebuild
//!
//! ## Contract
//!
//! - `Fn(<Event>) -> bool`: true for a `Modify(Data)` whose paths include a
//!   TypeScript file (`.ts`, `.tsx`, `.mts` or `.cts`).
//!
//! ## Limits
//!
//! - Other event kinds are not triggers.

/// Whether the loop would rebuild for this event: a `Modify(Data)` whose
/// paths include a TypeScript file (`.ts`, `.tsx`, `.mts` or `.cts`).
pub(crate) fn Fn(Event:&notify::Event) -> bool {

	matches!(
		Event.kind,

		notify::EventKind::Modify(notify::event::ModifyKind::Data(_))
	) && Event.paths.iter().any(|Path| {
		Path.extension()
			.and_then(|Each| Each.to_str())
			.is_some_and(|Each| matches!(Each, "ts" | "tsx" | "mts" | "cts"))
	})
}
