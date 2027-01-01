//! # CLI::Run::Inspect::FactTable::Product: the tables the server product owns
//!
//! ## Contract
//!
//! - `Fn(<Store>, &Fact::Scan::Outcome::Struct)`: writes the tables the server
//!   product owns (services, consumers, channels, commands, conditions,
//!   proxies, schemas), then merges S2 shapes, surfaces, invocations, sequences
//!   and flows by id, in one shard-group publish transaction covering the
//!   `Contract`, `Projection` and `Inventory` shards; the shard manifests are
//!   sealed in the same commit. The five mined tables (`statefamilies`,
//!   `events`, `keybindings`, `extensionpoints`, `menus`) are owned only by
//!   `FactTable::Mine::Fn`, so a fact pass writes each table once.
//! - `MUST` report every write through `Record`, which prints `not written:
//!   {why}` on failure.
//! - `MUST` dedup merged rows by id (mechanism: `sort_by` + `dedup_by`).
//!
//! ## Limits
//!
//! - It does not merge `mined` claims; `Fact::Fn` owns that merge.
//! - Read failures on merge inputs fall back to an empty row set (`Default`).

/// Write the tables the server product owns (services, consumers, channels,
/// commands, conditions, proxies, schemas) in one shard-group transaction.
pub fn Fn(Store:&str, Outcome:&crate::Fact::Scan::Outcome::ScanOutcomeRow) {

	let Path = std::path::Path::new(Store);

	if let Err(Why) = Store::Shard::Publish::Group::Fn(
		Path,

		&[Shard::Contract, Shard::Projection, Shard::Inventory],

		|| Publish(Path, Outcome),
	) {
		eprintln!("not written: {Why}");
	}
}

/// Write the product tables inside the shard-group transaction.
fn Publish(
	Path:&std::path::Path,

	Outcome:&crate::Fact::Scan::Outcome::ScanOutcomeRow,
) -> Result<usize, String> {

	let Scanned = Outcome.Scanned;

	let Skipped = Outcome.Skipped;

	Record::Scoped::Fn(
		"services",

		Store::Contract::Service::Write_With::Fn(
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

	Record::Scoped::Fn(
		"consumers",

		Store::Projection::Consumer::Write_With::Fn(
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

	Record::Scoped::Fn(
		"channels",

		Store::Contract::Channel::Write_With::Fn(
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

	Record::Scoped::Fn(
		"commands",

		Store::Contract::Command::Write_With(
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

	Record::Scoped::Fn(
		"conditions",

		Store::Contract::Condition::Write_With(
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

	Record::Scoped::Fn(
		"proxies",

		Store::Contract::Proxy::Write_With(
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

	Record::Scoped::Fn(
		"schemas",

		Store::Contract::Schema::Write_With::Fn(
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
	let mut Shapes =
		R!(Store::Inventory::S2::Family::Shape::Read(Path) |> Default);

	Shapes.extend(Store::Inventory::Join::Shapes_From_Schemas::Fn(
		&R!(Store::Contract::Schema::Read(Path) |> Default),
	));

	Shapes.sort_by(|A, B| A.ID.cmp(&B.ID));

	Shapes.dedup_by(|A, B| A.ID == B.ID);

	Record::Plain::Fn(
		"s2_shapes",

		Store::Inventory::S2::Family::Shape::Write(Path, &Shapes),
	);

	// The surface inventory is written last: the scanned surfaces plus the
	// N2 joins over the tables just written (proxy -> schema methods, route ->
	// command, boundary -> service), deduped by id.
	let Proxies = R!(Store::Contract::Proxy::Read(Path) |> Default);

	let Schemas = R!(Store::Contract::Schema::Read(Path) |> Default);

	let Commands = R!(Store::Contract::Command::Read(Path) |> Default);

	let Routes = R!(Store::Contract::Route::Read(Path) |> Default);

	let Boundaries = R!(Store::Interface::Boundary::Read(Path) |> Default);

	let Services = R!(Store::Contract::Service::Read(Path) |> Default);

	let mut Surfaces = Outcome.Surfaces.clone();

	Surfaces
		.extend(Store::Inventory::Join::Proxy_Methods::Fn(&Proxies, &Schemas));

	Surfaces
		.extend(Store::Inventory::Join::Command_Routes::Fn(&Routes, &Commands));

	Surfaces.extend(Store::Inventory::Join::Service_Boundaries::Fn(
		&Boundaries,

		&Services,
	));

	Surfaces.sort_by(|A, B| A.ID.cmp(&B.ID));

	Surfaces.dedup_by(|A, B| A.ID == B.ID);

	Record::Plain::Fn(
		"surfaces",

		Store::Inventory::Surface::Write(Path, &Surfaces),
	);

	// Derive the S2 invocation/sequence rows from the surface inventory and
	// merge them with the existing S2 rows by id.
	let Derived_S2 = Store::Inventory::Join::S2_From_Surfaces::Fn(&Surfaces);

	let mut Invocations =
		R!(Store::Inventory::S2::Family::Invocation::Read(Path) |> Default);

	Invocations.extend(Derived_S2.Invocations);

	Invocations.sort_by(|A, B| A.ID.cmp(&B.ID));

	Invocations.dedup_by(|A, B| A.ID == B.ID);

	Record::Plain::Fn(
		"s2_invocations",

		Store::Inventory::S2::Family::Invocation::Write(Path, &Invocations),
	);

	let mut Sequences =
		R!(Store::Inventory::S2::Family::Sequence::Read(Path) |> Default);

	Sequences.extend(Derived_S2.Sequences);

	Sequences.sort_by(|A, B| A.ID.cmp(&B.ID));

	Sequences.dedup_by(|A, B| A.ID == B.ID);

	Record::Plain::Fn(
		"s2_sequences",

		Store::Inventory::S2::Family::Sequence::Write(Path, &Sequences),
	);

	// One flow per sequence, merged with the existing S2 flows by id.
	let Derived_Flows =
		Store::Inventory::Join::Flows_From_Sequences::Fn(&Sequences);

	let mut Flows =
		R!(Store::Inventory::S2::Family::Flow::Read(Path) |> Default);

	Flows.extend(Derived_Flows);

	Flows.sort_by(|A, B| A.ID.cmp(&B.ID));

	Flows.dedup_by(|A, B| A.ID == B.ID);

	Record::Plain::Fn(
		"s2_flows",

		Store::Inventory::S2::Family::Flow::Write(Path, &Flows),
	);

	Ok(0)
}

/// Store-backed scanned fact family names whose canonical table digest is
/// sealed by `Seal_Digests` and verified by the Rest Fact stage state digest.
///
/// Derived from the one `Fact::Family::Families()` owner: every fact family
/// fed by the upstream OXC scan whose sections are Store sections (Contract,
/// Projection, Inventory, Lifecycle, Knowledge or the ExtensionPoint contract)
/// rather than Upstream/Runtime/Interface/Contribution projections.
pub fn Store_Tables() -> Vec<&'static str> {

	crate::Fact::Family::Families()
		.iter()
		.filter(|Family| {
			Family.Sources.iter().any(|Source| {
				Source.Kind == crate::Fact::Family::Source_Kind::Scan
					&& Source.Value == crate::Fact::Family::Upstream_Source
			})
		})
		.filter(|Family| {
			Family.Sections.iter().all(|Section| {
				Section.starts_with("Contract.")

					|| Section.starts_with("Projection.")

					|| Section.starts_with("Inventory.")

					|| Section.starts_with("Lifecycle.")

					|| Section.starts_with("Knowledge.")

					|| *Section == "Interface.ExtensionPoint"
			})
		})
		.map(|Family| Family.Name)
		.collect()
}

/// Seal the canonical digest of every store-backed scanned fact table in the
/// store metadata (`Metadata/Rest.Fact/StoreTables`) and seal every knowledge
/// shard manifest (`Store::Shard::Seal::All`) so `Facts::Check` and
/// `Store::Shard::Verify` detect drift in tables that no longer have a JSON
/// manifest entry.
///
/// # Errors
///
/// Returns a message when a table digest cannot be computed or the metadata
/// row cannot be written.
pub fn Seal_Digests(Store:&str) -> Result<usize, String> {

	let Path = std::path::Path::new(Store);

	let mut Digests = serde_json::Map::new();

	let Store_Snapshot = Store::Foundation::Family::Snapshot::Fn(Path)
		.map_err(|Why| format!("store snapshot: {Why}"))?;

	for Family in Store_Tables() {
		let Digest = Store_Snapshot
			.Digest(Family)
			.map_err(|Why| format!("store digest {Family}: {Why}"))?;

		Digests.insert(Family.to_string(), serde_json::Value::String(Digest));
	}

	let Count = Digests.len();

	drop(Store_Snapshot);

	Store::Foundation::Family::Write_Metadata::Fn(
		Path,

		"Metadata/Rest.Fact/StoreTables",

		&serde_json::Value::Object(Digests),
	)
	.map_err(|Why| format!("store digest metadata: {Why}"))?;

	Store::Shard::Seal::All::Fn(Path)?;

	Ok(Count)
}

use Store::Shard::Enum::StoreShardEnum as Shard;

use crate::CLI::Run::Service::Record;
