//! # Rewrite::Shapes::Payload::Table::Payload_Table


/// The payload table, in the order the programs prepend.
pub(crate) const Const:[Entry; 15] = [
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
		Name:"PartZIndex",

		Modules:Workbench_Entries,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Part_Z,

		Program:Cow::Borrowed(Part_Z),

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
		Name:"EagerExtensionActivation",

		Modules:Workbench_Entries,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Eager_Activation,

		Program:Cow::Borrowed(Eager_Activation),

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
];

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Payload::Contract::Entry::Struct as Entry;
use crate::Rewrite::Shapes::Payload::Entry::Workbench_Entries::Const as Workbench_Entries;
use crate::Rewrite::Shapes::Payload::Entry::WebView::Const as WebView;
use crate::Rewrite::Shapes::Payload::Entry::Lazy_Paint::Const as Lazy_Paint;
use crate::Rewrite::Shapes::Payload::Entry::Interactivity::Const as Interactivity;
use crate::Rewrite::Shapes::Payload::Entry::Paint_Prime::Const as Paint_Prime;
use crate::Rewrite::Shapes::Payload::Entry::Mac_Titlebar::Const as Mac_Titlebar;
use crate::Rewrite::Shapes::Payload::Entry::Part_Z::Const as Part_Z;
use crate::Rewrite::Shapes::Payload::Entry::Telemetry_Off::Const as Telemetry_Off;
use crate::Rewrite::Shapes::Payload::Entry::Polling::Const as Polling;
use crate::Rewrite::Shapes::Payload::Phase::Eager_Lifecycle::Const as Eager_Lifecycle;
use crate::Rewrite::Shapes::Payload::Phase::Eager_Activation::Const as Eager_Activation;
use crate::Rewrite::Shapes::Payload::Phase::Eager_Idle::Const as Eager_Idle;
