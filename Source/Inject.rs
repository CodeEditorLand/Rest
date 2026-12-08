//! # Inject: one marked program prepended to a module
//!
//! ## What this is
//!
//! Prepends a payload to a module as a self-invoking program under a marker:
//! `\n/* marker */\n(payload)();\n`. A module that already carries the marker
//! is returned as `AlreadyPresent`.
//!
//! ## Why it exists
//!
//! The `Inject/*` family in Output all share one shape: a small program that
//! must run before the workbench's own body, identified by a marker so a second
//! build is a no-op. What differed per transform was the payload, and Output
//! obtained it with `Function.prototype.toString()`, which serialises a
//! function's source and not its closure - so an injected function that read a
//! module binding was emitted incomplete.
//!
//! Here the payload is an explicit string. The caller decides where it comes
//! from: authored source, a generated fragment, or a future capture that
//! proves the program is closed. Nothing is inferred from a function value.
//!
//! ## What it refuses
//!
//! - An empty payload: refused, because a marker with no program is evidence of
//!   a mutation that did nothing.
//! - A second injection: the marker is the evidence, and the text is returned
//!   unchanged.
//! - A closure claim: this module cannot check that the payload's free
//!   variables resolve in the destination realm. That is a capture obligation,
//!   and it belongs to the caller.
//!
//! Implementation detail: the payload is wrapped in parentheses and invoked.
//! A payload that is already an expression or an IIFE is the caller's shape;
//! this function does not rewrite it.

/// What one injection did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
	/// The program was prepended.
	Prepended(String),

	/// The marker was already present.
	AlreadyPresent,

	/// The payload was empty.
	Refused,
}

/// Prepend one marked program to a module.
pub fn Fn(Text:&str, Marker:&str, Payload:&str) -> Outcome {
	match Text.contains(Marker) {
		true => {
			return Outcome::AlreadyPresent;
		},

		false => {},
	}

	match Payload.trim().is_empty() {
		true => {
			return Outcome::Refused;
		},

		false => {},
	}

	Outcome::Prepended(format!(
		"\n/* {} */\n({})();\n{}",
		Marker, Payload, Text
	))
}

/// The marker Output used for the macOS titlebar offset program.
pub const MacTitlebarOffsetMarker:&str = "__LAND_MAC_TITLEBAR_OFFSET__";

/// The module every workbench-startup injection targets.
pub const WorkbenchModule:&str =
	"vs/code/electron-browser/workbench/workbench.js";

/// The markers of the programs Output prepends to the workbench module.
///
/// The marker is the program's identity in the built text, so this list is what
/// tells a second build that a program is already there. The payload each
/// marker guards is not restated here: it stays the authoritative source its
/// Element owns until a capture or a generated fragment replaces it.
pub fn Markers() -> Vec<&'static str> {
	vec![
		"__LAND_DISABLE_LAZY_PAINT__",
		"__LAND_EAGER_EXTENSION_ACTIVATION__",
		"__LAND_EAGER_IDLE_VALUE__",
		"__LAND_EAGER_LIFECYCLE_PHASE__",
		"__LAND_MAC_TITLEBAR_OFFSET__",
		"__LAND_PART_ZINDEX__",
		"__LAND_STRIP_BACKGROUND_POLLING__",
		"__LAND_TAURI_DRAG_REGION__",
		"__LAND_TELEMETRY_CONSENT_OFF__",
		"__LAND_WEBVIEW_POLYFILLS__",
		"__LAND_WORKBENCH_INTERACTIVITY__",
		"__LAND_WORKBENCH_PAINT_PRIME__",
	]
}

/// Whether a module path is the workbench startup module.
pub fn IsWorkbench(Module:&str) -> bool {
	Module.replace('\\', "/").ends_with(WorkbenchModule)
}
