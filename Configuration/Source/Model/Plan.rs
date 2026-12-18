//! # Model::Plan: Rest's projection declarations and their renders
//!
//! ## What this is
//!
//! Rest's Model projections, each declared once with `Store::Projection!`:
//! `Services`, `Schemas`, `Commands`, `Conditions`, `Proxies`, `Channels`,
//! `Extensions` and `Workarounds`. The macro emits the plan (columns and
//! `{Field}` templates) and the render function over the store's rows.
//!
//! ## Why it exists
//!
//! The projection mechanism (render, digest, write, gate) is shared; the domain
//! knowledge (which columns, which fields) belongs to Rest and is declared here
//! as a plan, not hand-mapped row by row. The store is working state; git holds
//! text a reviewer can diff.
//!
//! ## What it refuses
//!
//! - An absent or unreadable store: reported by name, never projected as an
//!   empty table.
//! - A row mapped by hand: every row goes through the macro's serializer, and
//!   the shared `Store::Model::Fill` renders a missing or null field as `-`
//!   rather than failing the render (verified in
//!   `Substrate/Store/Source/Model.rs`).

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
