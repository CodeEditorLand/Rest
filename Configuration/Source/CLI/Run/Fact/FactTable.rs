//! # CLI::Run::FactTable: which fact tables a scan writes, and where
//!
//! ## Contract
//!
//! - `Product(&str, &Fact::Scan::Outcome)`: writes the tables the server
//!   product owns (services, consumers, channels, commands, keybindings, state
//!   families, events, conditions, proxies, schemas), then merges S2 shapes,
//!   surfaces, invocations, sequences and flows by id.
//! - `Mine(&str, &Fact::Scan::Outcome)`: writes the five mined tables the
//!   `facts` verb owns (state families, events, keybindings, extension points,
//!   menus).
//! - `MUST` report every write through `Record`, which prints `not written:
//!   {why}` on failure.
//! - `MUST` dedup merged rows by id.
//!
//! ## Limits
//!
//! - It does not merge `mined` claims; `Fact::Fn` owns that merge.
//! - Read failures on merge inputs fall back to an empty row set (`Default`).

use super::super::Record;

/// Write the tables the server product owns (services, consumers, channels,
/// commands, keybindings, state families, events, conditions, proxies,
/// schemas).
pub fn Product(Store:&str, Outcome:&crate::Fact::Scan::Outcome) {

	let Path = std::path::Path::new(Store);

	let Scanned = Outcome.Scanned;

	let Skipped = Outcome.Skipped;

	Record::Scoped(
		"services",

		Store::Service::Write_With(
			Path,

			&Outcome.Services,

			Scanned,

			Skipped,

			"rest:oxc:createDecorator",

			"services",
		),

		Scanned,

		Skipped,
	);

	Record::Scoped(
		"consumers",

		Store::Consumer::Write_With(
			Path,

			&Outcome.Consumers,

			Scanned,

			Skipped,

			"rest:oxc:createDecorator",

			"consumers",
		),

		Scanned,

		Skipped,
	);

	Record::Scoped(
		"channels",

		Store::Channel::Write_With(
			Path,

			&Outcome.Channels,

			Scanned,

			Skipped,

			"rest:oxc:registerChannel",

			"channels",
		),

		Scanned,

		Skipped,
	);

	Record::Scoped(
		"commands",

		Store::Command::Write_With(
			Path,

			&Outcome.Commands,

			Scanned,

			Skipped,

			"rest:oxc:registerCommand",

			"commands",
		),

		Scanned,

		Skipped,
	);

	Record::Scoped(
		"keybindings",

		Store::Keybinding::Write_With(
			Path,

			&Outcome.Keybindings,

			Scanned,

			Skipped,

			"rest:oxc:registerKeybinding",

			"keybindings",
		),

		Scanned,

		Skipped,
	);

	Record::Plain(
		"statefamilies",

		Store::StateFamily::Write(Path, &Outcome.StateFamilies),
	);

	Record::Plain("events", Store::Event::Write(Path, &Outcome.Events));

	Record::Scoped(
		"conditions",

		Store::Condition::Write_With(
			Path,

			&Outcome.Conditions,

			Scanned,

			Skipped,

			"rest:oxc:condition",

			"conditions",
		),

		Scanned,

		Skipped,
	);

	Record::Scoped(
		"proxies",

		Store::Proxy::Write_With(
			Path,

			&Outcome.Proxies,

			Scanned,

			Skipped,

			"rest:oxc:createProxyIdentifier",

			"proxies",
		),

		Scanned,

		Skipped,
	);

	Record::Scoped(
		"schemas",

		Store::Schema::Write_With(
			Path,

			&Outcome.Schemas,

			Scanned,

			Skipped,

			"rest:oxc:declaration",

			"schemas",
		),

		Scanned,

		Skipped,
	);

	// One S2Shape per scanned schema declaration, merged with any existing
	// shape rows by id.
	let mut Shapes = R!(Store::S2::Shape::Read(Path) |> Default);

	Shapes.extend(Store::Join::Shapes_From_Schemas(
		&R!(Store::Schema::Read(Path) |> Default),
	));

	Shapes.sort_by(|A, B| A.Id.cmp(&B.Id));

	Shapes.dedup_by(|A, B| A.Id == B.Id);

	Record::Plain("s2_shapes", Store::S2::Shape::Write(Path, &Shapes));

	// The surface inventory is written last: the scanned surfaces plus the
	// N2 joins over the tables just written (proxy -> schema methods, route ->
	// command, boundary -> service), deduped by id.
	let Proxies = R!(Store::Proxy::Read(Path) |> Default);

	let Schemas = R!(Store::Schema::Read(Path) |> Default);

	let Commands = R!(Store::Command::Read(Path) |> Default);

	let Routes = R!(Store::Route::Read(Path) |> Default);

	let Boundaries = R!(Store::Boundary::Read(Path) |> Default);

	let Services = R!(Store::Service::Read(Path) |> Default);

	let mut Surfaces = Outcome.Surfaces.clone();

	Surfaces.extend(Store::Join::Proxy_Methods(&Proxies, &Schemas));

	Surfaces.extend(Store::Join::Command_Routes(&Routes, &Commands));

	Surfaces.extend(Store::Join::Service_Boundaries(&Boundaries, &Services));

	Surfaces.sort_by(|A, B| A.Id.cmp(&B.Id));

	Surfaces.dedup_by(|A, B| A.Id == B.Id);

	Record::Plain("surfaces", Store::Surface::Write(Path, &Surfaces));

	// Derive the S2 invocation/sequence rows from the surface inventory and
	// merge them with the existing S2 rows by id.
	let Derived_S2 = Store::Join::S2_From_Surfaces(&Surfaces);

	let mut Invocations = R!(Store::S2::Invocation::Read(Path) |> Default);

	Invocations.extend(Derived_S2.Invocations);

	Invocations.sort_by(|A, B| A.Id.cmp(&B.Id));

	Invocations.dedup_by(|A, B| A.Id == B.Id);

	Record::Plain(
		"s2_invocations",

		Store::S2::Invocation::Write(Path, &Invocations),
	);

	let mut Sequences = R!(Store::S2::Sequence::Read(Path) |> Default);

	Sequences.extend(Derived_S2.Sequences);

	Sequences.sort_by(|A, B| A.Id.cmp(&B.Id));

	Sequences.dedup_by(|A, B| A.Id == B.Id);

	Record::Plain("s2_sequences", Store::S2::Sequence::Write(Path, &Sequences));

	// One flow per sequence, merged with the existing S2 flows by id.
	let Derived_Flows = Store::Join::Flows_From_Sequences(&Sequences);

	let mut Flows = R!(Store::S2::Flow::Read(Path) |> Default);

	Flows.extend(Derived_Flows);

	Flows.sort_by(|A, B| A.Id.cmp(&B.Id));

	Flows.dedup_by(|A, B| A.Id == B.Id);

	Record::Plain("s2_flows", Store::S2::Flow::Write(Path, &Flows));
}

/// Write the five mined tables the `facts` verb owns.
pub fn Mine(Store:&str, Outcome:&crate::Fact::Scan::Outcome) {

	let Path = std::path::Path::new(Store);

	let Scanned = Outcome.Scanned;

	let Skipped = Outcome.Skipped;

	Record::Scoped(
		"statefamilies",

		Store::StateFamily::Write(Path, &Outcome.StateFamilies),

		Scanned,

		Skipped,
	);

	Record::Plain("events", Store::Event::Write(Path, &Outcome.Events));

	Record::Scoped(
		"keybindings",

		Store::Keybinding::Write_With(
			Path,

			&Outcome.Keybindings,

			Scanned,

			Skipped,

			"rest:oxc:registerKeybinding",

			"keybindings",
		),

		Scanned,

		Skipped,
	);

	Record::Scoped(
		"extensionpoints",

		Store::ExtensionPoint::Write_With(
			Path,

			&Outcome.ExtensionPoints,

			Scanned,

			Skipped,

			"rest:oxc:registerExtensionPoint",

			"extensionpoints",
		),

		Scanned,

		Skipped,
	);

	Record::Scoped(
		"menus",

		Store::Menu::Write_With(
			Path,

			&Outcome.Menus,

			Scanned,

			Skipped,

			"rest:oxc:appendMenuItem",

			"menus",
		),

		Scanned,

		Skipped,
	);
}
