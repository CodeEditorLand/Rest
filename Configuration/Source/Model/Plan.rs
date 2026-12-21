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
//! - R17: the readers (`Read_*`) read the store rows when `Knowledge.redb`
//!   exists and fall back to the generated `Generated/Facts/<table>.json` tree
//!   when the store is absent; a missing tree reads as an empty row set.
//! - A missing or null field renders as `-` via `Store::Model::Fill` rather
//!   than failing the render (see `Substrate/Store/Source/Model.rs`).
//!
//! Because: the projection mechanism is shared; the domain knowledge (which
//! columns, which fields) belongs to Rest and is declared here as a plan.

/// Store-or-generated-tree readers (R17): the store rows when
/// `Knowledge.redb` exists, else the generated `Generated/Facts` table.
fn Read_Services(
	Store:&std::path::Path,
) -> Result<Vec<Store::Service::Type>, String> {
	crate::Model::Facts::Read("services", Store, Store::Service::Read)
}

fn Read_Schemas(
	Store:&std::path::Path,
) -> Result<Vec<Store::Schema::Type>, String> {
	crate::Model::Facts::Read("schemas", Store, Store::Schema::Read)
}

fn Read_Commands(
	Store:&std::path::Path,
) -> Result<Vec<Store::Command::Type>, String> {
	crate::Model::Facts::Read("commands", Store, Store::Command::Read)
}

fn Read_Conditions(
	Store:&std::path::Path,
) -> Result<Vec<Store::Condition::Type>, String> {
	crate::Model::Facts::Read("conditions", Store, Store::Condition::Read)
}

fn Read_Proxies(
	Store:&std::path::Path,
) -> Result<Vec<Store::Proxy::Type>, String> {
	crate::Model::Facts::Read("proxies", Store, Store::Proxy::Read)
}

fn Read_Channels(
	Store:&std::path::Path,
) -> Result<Vec<Store::Channel::Type>, String> {
	crate::Model::Facts::Read("channels", Store, Store::Channel::Read)
}

fn Read_Extensions(
	Store:&std::path::Path,
) -> Result<Vec<Store::Extension::Type>, String> {
	crate::Model::Facts::Read("extensions", Store, Store::Extension::Read)
}

fn Read_Workarounds(
	Store:&std::path::Path,
) -> Result<Vec<Store::Workaround::Type>, String> {
	crate::Model::Facts::Read("workarounds", Store, Store::Workaround::Read)
}

Store::Projection! {
	Services,

	"Services",

	Read_Services,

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

	Read_Schemas,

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

	Read_Commands,

	[
		("Id", "{Id}"),

		("Side", "{Side}"),

		("Module:Line", "{Module}:{Line}"),
	]
}

Store::Projection! {
	Conditions,

	"Conditions",

	Read_Conditions,

	[
		("Kind", "{Kind}"),

		("Expression", "{Expression}"),

		("Module:Line", "{Module}:{Line}"),
	]
}

Store::Projection! {
	Proxies,

	"Proxies",

	Read_Proxies,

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

	Read_Channels,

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

	Read_Extensions,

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

	Read_Workarounds,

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
