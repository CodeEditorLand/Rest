//! # Rewrite::Enablement: forward the disabled-extension list to Mountain
//!
//! ## What this is
//!
//! Wraps the workbench storage service's `store` and `remove` methods so a
//! write to VS Code's own disabled-extension key
//! (`extensionsIdentifiers/disabled`) also reaches Mountain through
//! `MountainIPCInvoke("extensions:setDisabled", ...)`.
//!
//! ## Why it exists
//!
//! The workbench keeps enablement state in its own IndexedDB storage, while
//! Mountain serves the extension list to Cocoon and drives activation. Without
//! this bridge a Disable click only changes the Extensions view: the extension
//! host keeps the extension in its registry and activates it. Forwarding the
//! write keeps the standard VS Code toggle authoritative for both the UI and
//! the extension host.
//!
//! ## What it refuses
//!
//! - A second rewrite: each anchor carries its own marker.
//! - A missing anchor: `Absent` (the dispatcher refuses the module).

use super::Outcome;

/// The marker the storage module carries for the `store` bridge.
pub const StoreMarker:&str = "/* __LAND_ENABLEMENT_STORE__ */";

/// The marker the storage module carries for the `remove` bridge.
pub const RemoveMarker:&str = "/* __LAND_ENABLEMENT_REMOVE__ */";

/// The exact anchor emitted for `AbstractStorageService.store`.
pub const StoreAnchor:&str =
	"store(key, value, scope, target, external = false) {";

/// The exact anchor emitted for `AbstractStorageService.remove`.
pub const RemoveAnchor:&str = "remove(key, scope, external = false) {";

/// The payload that forwards the written value to Mountain.
fn StorePayload() -> String {
	format!(
		"if (key === \"extensionsIdentifiers/disabled\") {{ try {{ \
		 const __LandInvoke = globalThis.__TAURI_INTERNALS__?.invoke ?? \
		 globalThis.__TAURI__?.core?.invoke ?? globalThis.__TAURI__?.invoke; \
		 if (typeof __LandInvoke === \"function\") \
		 __LandInvoke(\"MountainIPCInvoke\", {{ method: \
		 \"extensions:setDisabled\", params: [value] }}).catch(() => {{}}); }} \
		 catch {{}} }}"
	)
}

/// The payload that forwards a removal (empty disabled list) to Mountain.
fn RemovePayload() -> String {
	format!(
		"if (key === \"extensionsIdentifiers/disabled\") {{ try {{ \
		 const __LandInvoke = globalThis.__TAURI_INTERNALS__?.invoke ?? \
		 globalThis.__TAURI__?.core?.invoke ?? globalThis.__TAURI__?.invoke; \
		 if (typeof __LandInvoke === \"function\") \
		 __LandInvoke(\"MountainIPCInvoke\", {{ method: \
		 \"extensions:setDisabled\", params: [[]] }}).catch(() => {{}}); }} \
		 catch {{}} }}"
	)
}

/// Apply both bridges to the storage service module.
pub fn Fn(Text:&str) -> Outcome {
	let mut Current = Text.to_string();

	let mut Satisfied = true;

	for (Anchor, Payload, Marker) in [
		(StoreAnchor, StorePayload(), StoreMarker),
		(RemoveAnchor, RemovePayload(), RemoveMarker),
	] {
		match crate::Insert::Fn(&Current, Anchor, &Payload, Marker) {
			crate::Insert::Outcome::Inserted(Each) => {
				Current = Each;
			},

			crate::Insert::Outcome::AlreadyPresent => {},

			crate::Insert::Outcome::Absent(_)
			| crate::Insert::Outcome::Ambiguous(_)
			| crate::Insert::Outcome::Stale(_) => {
				Satisfied = false;
			},
		}
	}

	match Satisfied {
		false => Outcome::Absent,

		true => {
			match Current == Text {
				true => Outcome::AlreadyPresent,

				false => Outcome::Rewritten(Current),
			}
		},
	}
}
