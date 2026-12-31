//! # Test::FactSnapshot::StageCache: Rest Fact publish stage-cache matrix
//!
//! ## Contract
//!
//! - `FactStageCachesColdWarmAndExplainsChanges`: the Rest Fact publish stage
//!   has a semantic input digest (scan version, manifest identity, upstream
//!   source tree, side-pass inputs and serialized FactKinds) and a committed
//!   state digest (FactSnapshot manifest, FactScan row and sealed store-table
//!   metadata); a cold probe misses with `Cold`, recording the
//!   `fact:Rest.Fact#Output` virtual identity row turns the next probe into a
//!   `Hit`/`Current` with the same input and output digests.
//! - An upstream source change, a side-pass input change, a configuration
//!   change, a generator change and a committed-state change each miss with the
//!   exact `Input_Changed`, `Configuration_Changed`, `Generator_Changed` or
//!   `Output_Changed` reason; removing the committed store misses with
//!   `Output_Missing`; the `Outputs_Current` checker refuses empty, foreign and
//!   mismatched rows.
//! - With the cache disabled (`LAND_REACTOR_BUILD=0`) the probe reports
//!   `Uncached`/`Cache_Disabled`, `Record` returns false and writes no marker.
//! - `MUST` use temporary directories only, serialize every test and every
//!   environment mutation through one guard, and restore every variable.
//!
//! ## Limits
//!
//! - Drives `Fact::Stage` probe/record/state verification on a synthetic store;
//!   the full `Rest Fact` scan/publish body is exercised by the deferred
//!   `Rest.exe Fact` cold/warm verification command.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{
	path::{Path, PathBuf},
	sync::atomic::{AtomicUsize, Ordering},
};

use Hosted::Stage::{Cache_Status, Why_Rebuilt};
use LibraryRest::CLI::Run::Inspect::Fact::Stage;

fn Temp(Label: &str) -> TestSupport::Scratch::Temp::Guard {
	static NEXT: AtomicUsize = AtomicUsize::new(0);

	let Temp = TestSupport::Scratch::Temp::Fn(
		"land-rest-fact-stage",
		&format!("{Label}-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
	);

	std::fs::create_dir_all(Temp.Root.join("Target"))
		.expect("create temporary root");

	Temp
}

fn Store_Path(Root: &Path) -> PathBuf {
	Root.join(Common::Profile::Layout::Build::StoreFile::Const)
}

fn Seed_State(Root: &Path) {
	let Store = Store_Path(Root);

	if let Some(Parent) = Store.parent() {
		std::fs::create_dir_all(Parent).expect("create store directory");
	}

	let mut Manifest = Hosted::FactSnapshot::Manifest::New("Rest Fact", "1");

	Manifest.Upstream.Root =
		LibraryRest::Fact::Manifest::Upstream_Root.to_string();

	Manifest.Upstream.Commit = String::from("test");

	Manifest.Upstream.Scanned = 1;

	Store::Upstream::FactSnapshot::Write_Manifest(&Store, &Manifest)
		.expect("fact snapshot row");

	Store::Upstream::FactScan::Write(
		&Store,
		&[Store::Upstream::FactScan::Type {
			Key: String::from("Rest.Fact"),

			Matched: Vec::new(),

			Scanned: 1,

			Skipped: 0,
		}],
	)
	.expect("fact scan row");

	Store::Foundation::Family::Write_Metadata::Fn(
		&Store,
		"Metadata/Rest.Fact/StoreTables",
		&serde_json::json!({ "Service": "sealed-digest" }),
	)
	.expect("sealed store-table metadata");
}

#[test]
fn FactStageCachesColdWarmAndExplainsChanges() {
	let _Serial = Serial::Fn();

	let Temp = Temp("matrix");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	// Cold: no marker and no committed state yet.
	let Cold = Stage::Probe(Root);

	assert!(!Cold.Is_Hit());

	assert_eq!(Cold.Cache(), Cache_Status::Miss);

	assert_eq!(Cold.Why(), Why_Rebuilt::Cold);

	let Input = Cold.Input_Digest().to_string();

	assert!(!Input.is_empty());

	assert!(Stage::State_Digest(Root).is_none());

	// Output checker refuses empty, foreign and mismatched rows.
	assert_eq!(
		Stage::Outputs_Current(Root, &[]),
		Hosted::Stage::Cache::Output_State::Missing
	);

	assert_eq!(
		Stage::Outputs_Current(
			Root,
			&[Hosted::Stage::Cache::Output {
				At: String::from("other"),

				Digest: String::from("digest"),
			}],
		),
		Hosted::Stage::Cache::Output_State::Changed
	);

	Seed_State(Root);

	let State = Stage::State_Digest(Root).expect("committed state digest");

	assert!(Stage::Record(Root));

	let (Identity, Marker) =
		Marker_For::Fn(Root, Stage::Stage_Namespace, Stage::Stage_Name)
			.expect("rest fact marker");

	assert_eq!(Marker.Outputs.len(), 1);

	assert_eq!(Marker.Outputs[0].At, Stage::Output_At);

	assert_eq!(Marker.Outputs[0].Digest, State);

	assert_eq!(Marker.Input_Digest, Input);

	assert!(Marker.Generator.starts_with("Rest.Fact@"));

	assert_eq!(
		Marker.Output_Digest,
		Hosted::Stage::Cache::Digest_Outputs(&Marker.Outputs)
	);

	// Warm: same semantic inputs and committed state hit.
	let Warm = Stage::Probe(Root);

	assert!(Warm.Is_Hit());

	assert_eq!(Warm.Cache(), Cache_Status::Hit);

	assert_eq!(Warm.Why(), Why_Rebuilt::Current);

	assert_eq!(Warm.Input_Digest(), Input.as_str());

	// Identity explanations for generator, configuration and input changes.
	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Generator::Fn(&Identity), |Outputs| {
			Stage::Outputs_Current(Root, Outputs)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Generator_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Configuration::Fn(&Identity), |Outputs| {
			Stage::Outputs_Current(Root, Outputs)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Configuration_Changed)
	);

	assert_eq!(
		Probe_Why::Fn(Root, &Bumped_Input::Fn(&Identity), |Outputs| {
			Stage::Outputs_Current(Root, Outputs)
		}),
		(Cache_Status::Miss, Why_Rebuilt::Input_Changed)
	);

	// Upstream source change: the semantic upstream tree digest changes.
	Scratch::Write::Fn(
		Root,
		"Dependency/Microsoft/Dependency/Editor/src/vs/test.ts",
		"export const value = 1;\n",
	);

	let Changed = Stage::Probe(Root);

	assert_eq!(Changed.Cache(), Cache_Status::Miss);

	assert_eq!(Changed.Why(), Why_Rebuilt::Input_Changed);

	assert_ne!(Changed.Input_Digest(), Input.as_str());

	assert!(Stage::Record(Root));

	assert!(Stage::Probe(Root).Is_Hit());

	// Side-pass input change.
	Scratch::Write::Fn(
		Root,
		LibraryRest::Fact::Manifest::Inputs[1],
		"export const shell = 1;\n",
	);

	let Side = Stage::Probe(Root);

	assert_eq!(Side.Cache(), Cache_Status::Miss);

	assert_eq!(Side.Why(), Why_Rebuilt::Input_Changed);

	assert!(Stage::Record(Root));

	// Committed state change: the FactScan row changes -> Output_Changed.
	Store::Upstream::FactScan::Write(
		&Store_Path(Root),
		&[Store::Upstream::FactScan::Type {
			Key: String::from("Rest.Fact"),

			Matched: Vec::new(),

			Scanned: 2,

			Skipped: 0,
		}],
	)
	.expect("update fact scan row");

	let State_Changed = Stage::Probe(Root);

	assert_eq!(State_Changed.Cache(), Cache_Status::Miss);

	assert_eq!(State_Changed.Why(), Why_Rebuilt::Output_Changed);

	assert!(Stage::Record(Root));

	assert!(Stage::Probe(Root).Is_Hit());

	// Missing committed state -> Output_Missing.
	std::fs::remove_file(Store_Path(Root)).expect("remove store");

	let Missing = Stage::Probe(Root);

	assert_eq!(Missing.Cache(), Cache_Status::Miss);

	assert_eq!(Missing.Why(), Why_Rebuilt::Output_Missing);

	assert_eq!(
		Marker_Count::Fn(Root, Stage::Stage_Namespace, Stage::Stage_Name),
		1
	);
}

#[test]
fn FactStageDisabledCacheRunsUncachedAndRecordsNothing() {
	let _Serial = Serial::Fn();

	let Temp = Temp("disabled");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, false);

	Seed_State(Root);

	let Disabled = Stage::Probe(Root);

	assert!(!Disabled.Is_Hit());

	assert_eq!(Disabled.Cache(), Cache_Status::Uncached);

	assert_eq!(Disabled.Why(), Why_Rebuilt::Cache_Disabled);

	assert!(!Stage::Record(Root));

	assert_eq!(
		Marker_Count::Fn(Root, Stage::Stage_Namespace, Stage::Stage_Name),
		0
	);
}

use TestSupport::{
	Environment,
	Scratch,
	Serial,
	Stage::{
		Bumped_Configuration,
		Bumped_Generator,
		Bumped_Input,
		Marker_Count,
		Marker_For,
		Probe_Why,
	},
};
