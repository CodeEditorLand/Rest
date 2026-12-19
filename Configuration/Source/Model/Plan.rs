//! # Model::Plan: Rest's projection declarations and their renders
//!
//! ## Contract
//!
//! - `Store::Projection!` declarations for `Services`, `Schemas`, `Commands`,
//!   `Conditions`, `Proxies`, `Channels`, `Extensions` and `Workarounds`; each
//!   emits a plan (columns and `{Field}` templates) and a render function over
//!   the store's rows.
//! - `MUST` select only `Element == "Rest"` rows for `Workarounds` (mechanism:
//!   `Selection` closure).
//! - Refuses a hand-mapped row: every row goes through the macro's serializer
//!   (mechanism: `Store::Projection!`).
//!
//! ## Limits
//!
//! - Does not handle an absent or unreadable store here; the store read returns
//!   an error the caller propagates.
//! - A missing or null field renders as `-` via `Store::Model::Fill` rather
//!   than failing the render (see `Substrate/Store/Source/Model.rs`).
//!
//! Because: the projection mechanism is shared; the domain knowledge (which
//! columns, which fields) belongs to Rest and is declared here as a plan.

Store::Projection! {
	Services,

	"Services",

	Store::Service::Read,

	[
		("Id", "{Id}"),

		("Symbol", "{Symbol}"),

		("Side", "{Side}"),

		("Dependents", "{Dependents}"),

		("Module:Line", "{Module}:{Line}"),
	]
}

Store::Projection! {
	Schemas,

	"Schemas",

	Store::Schema::Read,

	[
		("Id", "{Id}"),

		("Kind", "{Kind}"),

		("Side", "{Side}"),

		("Module:Line", "{Module}:{Line}"),
	]
}

Store::Projection! {
	Commands,

	"Commands",

	Store::Command::Read,

	[
		("Id", "{Id}"),

		("Side", "{Side}"),

		("Module:Line", "{Module}:{Line}"),
	]
}

Store::Projection! {
	Conditions,

	"Conditions",

	Store::Condition::Read,

	[
		("Kind", "{Kind}"),

		("Expression", "{Expression}"),

		("Module:Line", "{Module}:{Line}"),
	]
}

Store::Projection! {
	Proxies,

	"Proxies",

	Store::Proxy::Read,

	[
		("Id", "{Id}"),

		("Interface", "{Interface}"),

		("Side", "{Side}"),

		("Module:Line", "{Module}:{Line}"),
	]
}

Store::Projection! {
	Channels,

	"Channels",

	Store::Channel::Read,

	[
		("Id", "{Id}"),

		("Service", "{Service}"),

		("Side", "{Side}"),

		("Module:Line", "{Module}:{Line}"),
	]
}

Store::Projection! {
	Extensions,

	"Extensions",

	Store::Extension::Read,

	[
		("Id", "{Id}"),

		("Directory", "{Directory}"),

		("Version", "{Version}"),

		("Main", "{Main}"),

		("Browser", "{Browser}"),

		("Dependencies", "{Dependencies}"),
	]
}

Store::Projection! {
	Workarounds,

	"Workarounds",

	Store::Workaround::Read,

	[
		("Id", "{Id}"),

		("Kind", "{Kind}"),

		("Cause", "{Cause}"),

		("Retire", "{Retire}"),

		("Target", "{Target}"),

		("Mechanism", "{Mechanism}"),

		("Status", "{Status}"),
	],

	Selection: |One: &serde_json::Value| One["Element"] == "Rest"
}
