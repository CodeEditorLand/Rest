//! # Inject: one marked program prepended to a module
//!
//! ## Contract
//!
//! - `Fn(<Text>, <Marker>, <Payload>) -> Outcome`: prepends `\n/* <Marker>
//!   */\n(<Payload>)();\n` to `<Text>`.
//! - `Outcome::Prepended(<Text>)`: the rewritten module; `AlreadyPresent` when
//!   `<Marker>` is already in `<Text>`; `Refused` when `<Payload>` is empty or
//!   whitespace.
//! - `Markers() -> Vec<&'static str>`: the markers of the programs Output
//!   prepends to the workbench module.
//! - `IsWorkbench(<Module>) -> bool`: whether `<Module>` ends with
//!   `WorkbenchModule` after normalising separators.
//! - Refuses an empty payload as a mutation (mechanism: `trim().is_empty()` +
//!   `Outcome::Refused`).
//! - Refuses a second injection when the marker is present: returns
//!   `AlreadyPresent` with the text unchanged (mechanism: `contains`).
//!
//! ## Limits
//!
//! - Does not check that the payload's free variables resolve in the
//!   destination realm; that capture obligation belongs to the caller.
//! - Does not rewrite a payload that is already an expression or IIFE.
//! - Does not escape `Marker`; a marker containing `*/` would break the comment
//!   wrapper.
//!
//! Implementation detail: the payload is wrapped in parentheses and invoked.
//! A payload that is already an expression or an IIFE is the caller's shape;
//! this function does not rewrite it.
//!
//! Because: `Function.prototype.toString()` serialises a function's source
//! and not its closure; an explicit string payload is the caller's obligation.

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
