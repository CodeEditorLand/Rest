//! # Rewrite::Shapes::Payload::Table::Schema: the shell-reality payload table as Schema + Instance<S: Schema>
//!
//! ## Contract
//!
//! - `PayloadTableSchema` implements `Common::Surface::Schema::Schema` with
//!   `Row = Rewrite::Shapes::Payload::Contract::Entry::Struct` (the existing
//!   typed payload row; no parallel row type or table).
//! - `PayloadTable_Instances()` wraps every payload row as an
//!   `Instance<PayloadTableSchema>` with a `Workbench` policy and
//!   `Rest.Rewrite.Shapes.Payload.Table` provenance; `PayloadTable_Rows()`
//!   returns the validated rows in declared prepend order, and
//!   `Payload_Table::Const` is a thin `LazyLock` projection of that owner.
//! - `Validate` requires a non-empty payload name and marker, at least one
//!   contained `.js` module suffix, and a program that either is empty (a
//!   shell polyfill bundled at tree build time, or a payload disabled by
//!   `Policy::Schema::PayloadDisabledSchema`) or carries its own marker.
//! - The `PartZIndex` program is assembled from the compiled injector only when
//!   `Payload_Table::Enabled("PartZIndex")` is true, so the disabled payload
//!   never pays for the OXC placeholder pass.
//! - `MUST NOT` author a second table: the rows here are the one table the
//!   `Live::Entries` and `Apply` consumers read through `Payload_Table::Const`.
//!
//! ## Limits
//!
//! - In-memory schema projection; the compiled program strings come from the
//!   existing `Entry/*` compiled assets (`include_str!` / `Part_Z::Fn`).

use std::borrow::Cow;

use Common::Surface::Graph::{Kind, NodeKind};
use Common::Surface::Schema::{Instance, Policy, Provenance, Schema as SurfaceSchema};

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
};

fn Provenance_Of(Generator:&str) -> Provenance::Struct {
	Provenance::Struct {
		Generator:Generator.to_string(),

		Upstream_Version:String::new(),

		Upstream_Digest:String::new(),

		Certificate:String::new(),
	}
}

fn Policy_Of(Capability:&str) -> Policy::Struct {
	Policy::Struct {
		Reply:String::new(),

		Effect:String::new(),

		Guard:String::from("Policy"),

		Scope:String::from("Global"),

		Capability:Capability.to_string(),

		Tier:String::from("All"),
	}
}

fn Contained(Relative:&str) -> bool {
	!Relative.is_empty()
		&& !Relative.starts_with('/')
		&& !Relative.contains('\\')
		&& !Relative
			.split('/')
			.any(|Segment| Segment.is_empty() || Segment == "..")
}

/// One shell-reality payload Rest prepends to a workbench entry module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct PayloadTableSchema;

impl Kind for PayloadTableSchema {
	type Row = Entry;

	const Kind:NodeKind::Enum = NodeKind::Enum::Policy;
}

impl SurfaceSchema for PayloadTableSchema {
	type Policy = Policy::Struct;

	type Provenance = Provenance::Struct;

	const Name:&'static str = "RestPayloadTable";

	fn Columns() -> &'static [&'static str] {
		&["Name", "Modules", "Marker", "Program", "UI"]
	}

	fn Validate(Row:&Self::Row) -> Result<(), String> {
		if Row.Name.trim().is_empty() {
			return Err(String::from("payload row needs a name"));
		}

		if Row.Marker.trim().is_empty() {
			return Err(format!("payload `{}` needs a marker", Row.Name));
		}

		if Row.Modules.is_empty() {
			return Err(format!(
				"payload `{}` must target at least one module",
				Row.Name
			));
		}

		for Module in Row.Modules {
			if !Contained(Module) || !Module.ends_with(".js") {
				return Err(format!(
					"payload `{}` module `{Module}` must be a contained .js path",
					Row.Name
				));
			}
		}

		if !Row.Program.is_empty() && !Row.Program.contains(Row.Marker) {
			return Err(format!(
				"payload `{}` program must carry its marker `{}`",
				Row.Name, Row.Marker
			));
		}

		Ok(())
	}
}

/// Wrap every shell-reality payload as an `Instance<PayloadTableSchema>`.
pub(crate) fn PayloadTable_Instances() -> Vec<Instance<PayloadTableSchema>> {
	let Rows:[Entry; 15] = [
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

			// `PartZIndex` is disabled in `Policy::Schema::PayloadDisabledSchema`;
			// `Live::Entries` filters it out before reading `Program`. Only
			// assemble the injector when the payload is re-enabled, so the OXC
			// placeholder pass is not paid for on every first rewrite while it
			// stays off.
			Program:match super::Enabled("PartZIndex") {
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
	];

	Rows.into_iter()
		.map(|Row| {
			Instance::With_Policy(
				format!("Payload@{}", Row.Name),

				Row,

				Policy_Of("Workbench"),

				Provenance_Of("Rest.Rewrite.Shapes.Payload.Table"),
			)
		})
		.collect()
}

/// The validated shell-reality payload rows in declared prepend order.
pub(crate) fn PayloadTable_Rows() -> Vec<Entry> {
	PayloadTable_Instances()
		.into_iter()
		.map(|Each| Each.Row)
		.collect()
}

#[cfg(test)]
mod Tests {
	use std::borrow::Cow;

	use Common::Surface::Schema::{Knowledge, Schema as _};

	#[test]
	fn Payload_Table_Rows_Project_To_Valid_Knowledge() {
		let Rows = super::PayloadTable_Rows();

		assert_eq!(Rows.len(), 15);

		assert_eq!(
			Rows.iter().map(|Each| Each.Name).collect::<Vec<_>>(),
			vec![
				"WebViewPolyfills",
				"DisableLazyPaint",
				"WorkbenchInteractivity",
				"WorkbenchPaintPrime",
				"MacTitlebarOffset",
				"TitlebarIcon",
				"PartZIndex",
				"TelemetryConsentOff",
				"StripBackgroundPolling",
				"EagerLifecyclePhase",
				"EagerIdleValue",
				"PolyfillTelemetry",
				"PolyfillProcess",
				"PolyfillFileProtocol",
				"PolyfillIPCRenderer",
			]
		);

		let mut Unique = Rows.iter().map(|Each| Each.Name).collect::<Vec<_>>();

		Unique.sort_unstable();

		Unique.dedup();

		assert_eq!(Unique.len(), Rows.len());

		assert!(
			Knowledge::<super::PayloadTableSchema>::From(
				super::PayloadTable_Instances(),
				"1",
				"All",
				"Rest.Rewrite.Shapes.Payload.Table",
				"Default",
			)
			.Validate()
			.is_ok()
		);

		assert_eq!(super::super::Const.len(), 15);

		let PartZ = Rows
			.iter()
			.find(|Each| Each.Name == "PartZIndex")
			.expect("PartZIndex row");

		assert!(
			!super::super::Enabled("PartZIndex") && PartZ.Program.is_empty(),
			"a disabled payload must not assemble or carry a program"
		);
	}

	#[test]
	fn Invalid_Payload_Rows_Are_Rejected() {
		fn Row(
			Name:&'static str,
			Modules:&'static [&'static str],
			Marker:&'static str,
			Program:Cow<'static, str>,
		) -> crate::Rewrite::Shapes::Payload::Contract::Entry::Struct {
			crate::Rewrite::Shapes::Payload::Contract::Entry::Struct {
				Name,
				Modules,
				Marker,
				Program,
				UI:false,
			}
		}

		assert!(
			super::PayloadTableSchema::Validate(&Row(
				"Example",
				&["vs/code/browser/workbench/workbench.js"],
				"__LAND_EXAMPLE__",
				Cow::Borrowed("/*! __LAND_EXAMPLE__ */"),
			))
			.is_ok()
		);

		assert!(
			super::PayloadTableSchema::Validate(&Row(
				"",
				&["vs/code/browser/workbench/workbench.js"],
				"__LAND_EXAMPLE__",
				Cow::Borrowed("/*! __LAND_EXAMPLE__ */"),
			))
			.is_err()
		);

		assert!(
			super::PayloadTableSchema::Validate(&Row(
				"Example",
				&[],
				"__LAND_EXAMPLE__",
				Cow::Borrowed("/*! __LAND_EXAMPLE__ */"),
			))
			.is_err()
		);

		assert!(
			super::PayloadTableSchema::Validate(&Row(
				"Example",
				&["../escape.js"],
				"__LAND_EXAMPLE__",
				Cow::Borrowed("/*! __LAND_EXAMPLE__ */"),
			))
			.is_err()
		);

		assert!(
			super::PayloadTableSchema::Validate(&Row(
				"Example",
				&["vs/code/browser/workbench/workbench.js"],
				"__LAND_EXAMPLE__",
				Cow::Borrowed("/*! no marker */"),
			))
			.is_err()
		);
	}
}