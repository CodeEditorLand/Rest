//! # CLI::Run::Inspect::Fact::Stage: content-addressed stage cache for the Rest Fact publish
//!
//! ## Contract
//!
//! - `Stage_Namespace` / `Stage_Name` / `Stage_Generator()`: the semantic stage
//!   identity (`rest-fact`, `publish`, `Rest.Fact@<scan version>:<manifest
//!   version>:<schema>`). The scan cache version is the semantic
//!   `Fact::Scan::Cache::Version::Fn()`
//!   (`Schema|Collector_Version|Codec_Version`), never a binary size or
//!   modification time.
//! - `Input_Digest(Root)`: semantic digest of every Rest Fact input: the scan
//!   cache version, the manifest generator/version, the content digest of the
//!   active upstream source tree (`<Root>/<active root>/src`, root/version/digest
//!   from `Fact::Upstream::Identity`), the content digest of every declared
//!   side-pass input file and input directory, and the
//!   serialized `Store::Knowledge::FactKind` rows. Missing inputs contribute
//!   their path and a `missing` marker so creating one changes the digest.
//! - `State_Digest(Root)`: semantic digest of the committed fact state: the
//!   typed `Store::Upstream::FactSnapshot` manifest, the typed
//!   `Store::Upstream::FactScan` coverage row, the sealed store-table digest
//!   metadata (`Metadata/Rest.Fact/StoreTables`) and the current canonical
//!   digest of every `FactTable::Product::Store_Tables` family (so a tampered
//!   fact table changes the state even when the sealed metadata is unchanged),
//!   each through the existing `Hosted::FactScan::Digest::JSON`,
//!   `Hosted::Digest::Bytes` and `Store::Foundation::Family::Snapshot` owners.
//!   `None` when the committed snapshot, scan row, sealed metadata or family
//!   digest is absent.
//! - `Identity(Root)`: `Hosted::Stage::Cache::Identity` for the `rest-fact`
//!   slot with `Input_Digest(Root)` and a configuration digest folding the
//!   stage, schema, manifest schema/generator/version and scan version.
//! - `Probe(Root) -> Decision`: probes the shared stage cache; a hit requires
//!   the recorded `fact:Rest.Fact#Output` virtual identity row's digest to
//!   equal the current `State_Digest(Root)`. The returned `Decision` always
//!   carries the semantic input digest and, on a miss, the cache status and
//!   rebuild reason (`Cold`, `Input_Changed`, `Configuration_Changed`,
//!   `Generator_Changed`, `Output_Missing`, `Output_Changed`,
//!   `Cache_Disabled`).
//! - `Record(Root) -> bool`: records the current committed state as the single
//!   `fact:Rest.Fact#Output` virtual identity row through
//!   `Hosted::Stage::Cache::Record`; never stores an object (the state digest
//!   is verified by `State_Digest`, not restored) and never fails the verb.
//! - `Outputs_Current(Root, Outputs)`: the output checker used by `Probe`; an
//!   empty or foreign row list is `Missing`/`Changed` and a missing committed
//!   state is `Missing`.
//!
//! ## Limits
//!
//! - The marker is advisory: a stale key, missing/corrupt state or disabled
//!   cache always misses and runs the scan and publish body; the stage cache
//!   never decides semantic freshness beyond the semantic input and state
//!   digests.
//! - `Input_Digest` hashes the upstream source tree and side-pass inputs on
//!   every probe through `Hosted::Digest::Tree` (the shared metadata-validated
//!   digest owner); it never uses a binary stamp.
//!
//! Because: a warm `Rest Inspect Fact` whose semantic inputs and committed
//! fact state are unchanged can return without scanning or publishing, while
//! any input, configuration, generator or committed-state change misses and
//! re-runs the existing owner.

/// Schema tag of one Rest Fact stage identity.
pub const Schema:&str = "land.fact-stage/1";

/// Stage-cache namespace of the Rest Fact publish stage.
pub const Stage_Namespace:&str = "rest-fact";

/// Stage-cache slot name of the Rest Fact publish stage.
pub const Stage_Name:&str = "publish";

/// Virtual identity row recorded for the committed fact state.
pub const Output_At:&str = "fact:Rest.Fact#Output";

/// Generator identity of the Rest Fact publish stage.
pub fn Stage_Generator() -> String {

	format!(
		"Rest.Fact@{}:{}:{}",

		crate::Fact::Scan::Cache::Version::Fn(),

		crate::Fact::Manifest::Version,

		Schema
	)
}

fn Store_Path(Root:&std::path::Path) -> std::path::PathBuf {

	Root.join(Common::Profile::Layout::Build::StoreFile::Const)
}

/// Semantic input digest of the Rest Fact publish stage on `Root`.
pub fn Input_Digest(Root:&std::path::Path) -> String {

	let mut Parts:Vec<String> = vec![
		format!("version={}", crate::Fact::Scan::Cache::Version::Fn()),

		format!("generator={}", crate::Fact::Manifest::Generator),

		format!("manifest={}", crate::Fact::Manifest::Version),

		format!("schema={Schema}"),
	];

	let Upstream = crate::Fact::Upstream::Identity::Resolve(Root);

	let Upstream_Source = Root.join(&Upstream.Root).join("src");

	match Hosted::Digest::Tree::Directory(&Upstream_Source) {
		Ok((Digest, Bytes)) => {
			Parts.push(format!("upstream-root={}", Upstream.Root));

			Parts.push(format!("upstream-version={}", Upstream.Version));

			Parts.push(format!("upstream={Digest}:{Bytes}"));
		},

		Err(_) => Parts.push(String::from("upstream=missing")),
	}

	for Relative in crate::Fact::Manifest::Inputs {
		let Active = crate::Fact::Upstream::Identity::Input_Relative(
			Relative,

			&Upstream.Root,
		);

		let At = Root.join(&Active);

		match Hosted::Digest::Tree::File(&At) {
			Ok((Digest, Bytes)) => {
				Parts.push(format!("input={Active}:{Digest}:{Bytes}"));
			},

			Err(_) => Parts.push(format!("input={Active}:missing")),
		}
	}

	for Relative in crate::Fact::Manifest::Input_Directories {
		let At = Root.join(Relative);

		match Hosted::Digest::Tree::Directory(&At) {
			Ok((Digest, Bytes)) => {
				Parts.push(format!("directory={Relative}:{Digest}:{Bytes}"));
			},

			Err(_) => Parts.push(format!("directory={Relative}:missing")),
		}
	}

	let Store = Store_Path(Root);

	let Kinds = Store::Knowledge::FactKind::Read(std::path::Path::new(&Store))
		.unwrap_or_default();

	let Kinds_Digest =
		Hosted::FactScan::Digest::JSON::Fn(&Kinds).unwrap_or_default();

	Parts.push(format!("kinds={Kinds_Digest}"));

	let Refs:Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

/// Semantic digest of the committed fact state on `Root`.
pub fn State_Digest(Root:&std::path::Path) -> Option<String> {

	let Store = Store_Path(Root);

	let Manifest = Store::Upstream::FactSnapshot::Read_Manifest(&Store).ok()?;

	let Scan =
		Store::Upstream::FactScan::Read(&Store).ok()?.into_iter().next()?;

	let Sealed = Store::Foundation::Family::Read_Metadata::Fn(
		&Store,

		"Metadata/Rest.Fact/StoreTables",
	)
	.ok()??;

	let Manifest_Digest = Hosted::FactScan::Digest::JSON::Fn(&Manifest)?;

	let Scan_Digest = Hosted::FactScan::Digest::JSON::Fn(&Scan)?;

	let Sealed_Digest = Hosted::Digest::Bytes::Fn(&Sealed);

	let Store_Snapshot =
		Store::Foundation::Family::Snapshot::Fn(&Store).ok()?;

	let mut Family_Parts:Vec<String> = Vec::new();

	for Family in
		crate::CLI::Run::Inspect::Fact::FactTable::Product::Store_Tables()

	{
		let Digest = Store_Snapshot.Digest(Family).ok()?;

		Family_Parts.push(format!("{Family}={Digest}"));
	}

	drop(Store_Snapshot);

	let Family_Refs:Vec<&str> =
		Family_Parts.iter().map(String::as_str).collect();

	let Family_Digest = Hosted::Stage::Digest_Parts(&Family_Refs);

	Some(Hosted::Stage::Digest_Parts(&[
		Manifest_Digest.as_str(),

		Scan_Digest.as_str(),

		Sealed_Digest.as_str(),

		Family_Digest.as_str(),
	]))
}

/// Configuration digest of the Rest Fact publish stage.
pub fn Configuration_Digest() -> String {

	let Version = crate::Fact::Scan::Cache::Version::Fn();

	let Parts:Vec<&str> = vec![
		"stage=rest-fact",

		"schema=land.fact-stage/1",

		Hosted::FactSnapshot::Schema,

		crate::Fact::Manifest::Generator,

		crate::Fact::Manifest::Version,

		&Version,
	];

	Hosted::Stage::Digest_Parts(&Parts)
}

/// Stage identity of the Rest Fact publish stage.
pub fn Identity(Root:&std::path::Path) -> Hosted::Stage::Cache::Identity {

	Hosted::Stage::Cache::Identity::New(
		Stage_Namespace,

		Stage_Name,

		&Stage_Generator(),
	)
	.With_Input(&Input_Digest(Root))
	.With_Configuration(&Configuration_Digest())
}

/// Result of one Rest Fact stage probe.
pub enum Decision {

	/// The committed fact state matches the recorded virtual identity row.
	Hit { Input_Digest:String, Output_Digest:String },

	/// The scan and publish body must run.
	Miss {
		Input_Digest:String,

		Cache:Hosted::Stage::Cache_Status,

		Why:Hosted::Stage::Why_Rebuilt,
	},
}

impl Decision {

	/// Cache outcome of this probe.
	pub fn Cache(&self) -> Hosted::Stage::Cache_Status {
		match self {
			Decision::Hit { .. } => Hosted::Stage::Cache_Status::Hit,

			Decision::Miss { Cache, .. } => *Cache,
		}
	}

	/// Why the stage ran or its outputs were current.
	pub fn Why(&self) -> Hosted::Stage::Why_Rebuilt {
		match self {
			Decision::Hit { .. } => Hosted::Stage::Why_Rebuilt::Current,

			Decision::Miss { Why, .. } => *Why,
		}
	}

	/// Semantic input digest of this probe.
	pub fn Input_Digest(&self) -> &str {
		match self {
			Decision::Hit { Input_Digest, .. } => Input_Digest,

			Decision::Miss { Input_Digest, .. } => Input_Digest,
		}
	}

	/// Whether the committed fact state is current for the input identity.
	pub fn Is_Hit(&self) -> bool { matches!(self, Decision::Hit { .. }) }
}

/// Whether the recorded outputs are current for the committed fact state.
pub fn Outputs_Current(
	Root:&std::path::Path,

	Outputs:&[Hosted::Stage::Cache::Output],
) -> Hosted::Stage::Cache::Output_State {

	if Outputs.len() != 1 {
		return Hosted::Stage::Cache::Output_State::Missing;
	}

	let Each = &Outputs[0];

	if Each.At != Output_At {
		return Hosted::Stage::Cache::Output_State::Changed;
	}

	match State_Digest(Root) {
		Some(Digest) if Digest == Each.Digest => {
			Hosted::Stage::Cache::Output_State::Current
		},

		Some(_) => Hosted::Stage::Cache::Output_State::Changed,

		None => Hosted::Stage::Cache::Output_State::Missing,
	}
}

/// Probe the shared stage cache for the Rest Fact publish stage.
pub fn Probe(Root:&std::path::Path) -> Decision {

	let Identity = Identity(Root);

	let Input = Identity.Input_Digest.clone();

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Probed = Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
		Outputs_Current(Root, Outputs)
	});

	match Probed {
		Hosted::Stage::Cache::Probe::Hit(Marker) => {
			Decision::Hit {
				Input_Digest:Input,

				Output_Digest:Marker.Output_Digest,
			}
		},

		Hosted::Stage::Cache::Probe::Miss { Cache, Why } => {
			Decision::Miss { Input_Digest:Input, Cache, Why }
		},
	}
}

/// Record the current committed fact state in the shared stage cache.
pub fn Record(Root:&std::path::Path) -> bool {

	let Some(Digest) = State_Digest(Root) else {
		return false;
	};

	let Identity = Identity(Root);

	let Outputs =
		vec![Hosted::Stage::Cache::Output { At:Output_At.to_string(), Digest }];

	let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Marker = Hosted::Stage::Cache::Marker::New(
		"Rest.Fact",

		&Identity,

		&Output_Digest,

		Outputs,
	);

	Hosted::Stage::Cache::Record(
		&Hosted::Stage::Cache::Manager_Of(Root),

		Root,

		&Identity,

		&Marker,
	)
}
