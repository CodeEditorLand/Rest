//! # Rewrite::Shapes::Payload::Table::Payload_Table
//!
//! ## Contract
//!
//! - `Const`: the payload table, in the order the programs prepend. It is a
//!   `LazyLock` because `PartZIndex` assembles its program from the compiled
//!   injector and the sibling stylesheet asset at first use, and only when that
//!   payload is enabled; a disabled payload carries no program so the first
//!   rewrite never pays for assembling code that cannot be emitted.
//! - Disabled payloads are projected as `Policy::Schema::PayloadDisabledSchema`
//!   rows (`PayloadDisabled_Instances`), temporarily switched off without
//!   deleting their definitions from this table. `Live::Entries()` filters
//!   these names out, so a disabled payload contributes neither its program nor
//!   its marker to generated workbench output and cannot be re-introduced
//!   through a live payload directory.
//! - `Enabled(Name)`: whether a payload name is not in the schema's disabled
//!   payload rows.
//! - The lazy-paint, interactivity and macOS titlebar offset stylesheets live
//!   as real `.css` assets under `Rewrite/Style/`, emitted by `Apply::Files`
//!   through `Table::Asset_Table`. Their payload programs link the emitted
//!   asset instead of assembling CSS strings at runtime.
//!
//! ## Disabled for now
//!
//! - `PartZIndex` is disabled: the injected z-index ladder broke workbench
//!   layering, leaving HTML `.monaco-action-bar` menus rendering behind the
//!   workbench. To re-enable it, remove the `PartZIndex` row from
//!   `Policy::Schema::PayloadDisabled_Instances()`; the entry, its compiled
//!   injector (`Entry/Part_Z.rs`), and its stylesheet
//!   (`Program/Payload/PartZIndex.css`) are preserved.

/// Whether the named payload is enabled (not listed in the disabled payload schema rows).
pub(crate) fn Enabled(Name:&str) -> bool {
	!crate::Policy::Schema::PayloadDisabled_Names()
		.iter()
		.any(|Each| *Each == Name)
}

/// The payload table, in the order the programs prepend.
pub(crate) static Const:std::sync::LazyLock<[Entry; 15]> =
	std::sync::LazyLock::new(Build);

/// Build the payload table once, in declared order.
fn Build() -> [Entry; 15] {
	[
	Entry {

		Name:"WebViewPolyfills",

		Modules:Workbench_Entries,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_WebView,

		Program:Cow::Borrowed(WebView),

		UI:false,
	},

	Entry {

		Name:"DisableLazyPaint",

		Modules:Workbench_Entries,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Lazy_Paint,

		Program:Cow::Borrowed(Lazy_Paint),

		UI:true,
	},

	Entry {

		Name:"WorkbenchInteractivity",

		Modules:Workbench_Entries,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Interactivity,

		Program:Cow::Borrowed(Interactivity),

		UI:true,
	},

	Entry {

		Name:"WorkbenchPaintPrime",

		Modules:Workbench_Entries,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Paint_Prime,

		Program:Cow::Borrowed(Paint_Prime),

		UI:true,
	},

	Entry {

		Name:"MacTitlebarOffset",

		Modules:Workbench_Entries,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Mac_Titlebar,

		Program:Cow::Borrowed(Mac_Titlebar),

		UI:false,
	},

	Entry {

		Name:"TitlebarIcon",

		Modules:Workbench_Entries,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Titlebar_Icon,

		Program:Cow::Borrowed(Titlebar_Icon),

		UI:true,
	},

	Entry {

		Name:"PartZIndex",

		Modules:Workbench_Entries,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Part_Z,

		// `PartZIndex` is disabled in `Policy::Schema::PayloadDisabledSchema`; `Live::Entries` filters it
		// out before reading `Program`. Only assemble the injector when the
		// payload is re-enabled, so the OXC placeholder pass is not paid for
		// on every first rewrite while it stays off.
		Program:match Enabled("PartZIndex") {
			true => Cow::Owned(Part_Z().to_string()),

			false => Cow::Borrowed(""),
		},

		UI:true,
	},

	Entry {

		Name:"TelemetryConsentOff",

		Modules:Workbench_Entries,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Telemetry_Off,

		Program:Cow::Borrowed(Telemetry_Off),

		UI:false,
	},

	Entry {

		Name:"StripBackgroundPolling",

		Modules:Workbench_Entries,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Polling,

		Program:Cow::Borrowed(Polling),

		UI:false,
	},

	Entry {

		Name:"EagerLifecyclePhase",

		Modules:Workbench_Entries,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Eager_Lifecycle,

		Program:Cow::Borrowed(Eager_Lifecycle),

		UI:false,
	},

	Entry {

		Name:"EagerIdleValue",

		Modules:Workbench_Entries,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Eager_Idle,

		Program:Cow::Borrowed(Eager_Idle),

		UI:true,
	},

	Entry {

		Name:"PolyfillTelemetry",

		Modules:Workbench_Entries,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Polyfill_Telemetry,

		Program:Cow::Borrowed(""),

		UI:false,
	},

	Entry {

		Name:"PolyfillProcess",

		Modules:Workbench_Entries,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Polyfill_Process,

		Program:Cow::Borrowed(""),

		UI:false,
	},

	Entry {

		Name:"PolyfillFileProtocol",

		Modules:Workbench_Entries,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Polyfill_File_Protocol,

		Program:Cow::Borrowed(""),

		UI:false,
	},

	Entry {

		Name:"PolyfillIPCRenderer",

		Modules:Workbench_Entries,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Polyfill_IPC,

		Program:Cow::Borrowed(""),

		UI:false,
	},
	]
}

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::{
		Contract::Entry::Struct as Entry,
		Entry::{
			Interactivity::Const as Interactivity,
			Lazy_Paint::Const as Lazy_Paint,
			Mac_Titlebar::Const as Mac_Titlebar,
			Paint_Prime::Const as Paint_Prime,
			Part_Z::Fn as Part_Z,
			Polling::Const as Polling,
			Telemetry_Off::Const as Telemetry_Off,
			Titlebar_Icon::Const as Titlebar_Icon,
			WebView::Const as WebView,
			Workbench_Entries::Const as Workbench_Entries,
		},
		Phase::{
			Eager_Idle::Const as Eager_Idle,
			Eager_Lifecycle::Const as Eager_Lifecycle,
		},
	},
	Program::Contract::Effect::Enum as Effect,
};
