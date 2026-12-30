//! # Test::FactSnapshot::SidePassCache: semantic per-derivation side-pass cache
//!
//! ## Contract
//!
//! - `SidePass_Cache_Cold_Warm_Input_Change_And_Removal`: cold probe misses;
//!   recording a marker makes a warm probe hit with the exact stored rows;
//!   changing the semantic input file misses with `Input_Changed` and a new
//!   record makes it warm again; removing/changing the store output misses with
//!   `Output_Changed`/`Output_Missing` and restoring rows returns to a hit;
//!   removing/recreating the input file misses then hits; removing the store
//!   file misses with `Output_Missing` and rewriting the same rows returns to a
//!   hit. Hit probes leave the table digest and rows unchanged (equivalence
//!   with uncached rows and idempotency).
//! - `SidePass_Cache_Catalog_Surfaces_Object_Roundtrip`: ExtensionCatalog
//!   records its contribution surfaces as a content-addressed section object;
//!   a hit decodes the same surfaces, and deleting the object turns the next
//!   probe into `Output_Missing` until re-recorded.
//! - `SidePass_Cache_VSCodeSchema_File_Output_Removal`: VSCodeSchema output
//!   digest covers its generated files; deleting one file misses until the
//!   file is restored.
//! - `SidePass_Cache_Prune_Evicts_Removed_Stale_And_Corrupt_Markers`: bounded
//!   GC removes markers for removed kinds, stale inputs/outputs, stale
//!   owner/schema payloads, corrupt payloads and corrupt envelopes, keeps valid
//!   markers and unrelated stage-cache namespaces, and heals through `Record`.
//! - `SidePass_Cache_Prune_Sweeps_Orphaned_Catalog_Object_And_Invalidate_Hooks`:
//!   a corrupt cached surfaces object misses and `Record` heals it; a stale
//!   catalog marker evicts and its orphaned surfaces object is swept;
//!   `Invalidate_Kind` evicts only the named kind and `Invalidate` evicts all
//!   side-pass markers and sweeps unreferenced objects.
//! - `SidePass_Cache_Shard_Migration_Compaction_And_Sharded_Store_Equivalence`:
//!   a shard-published/sealed store equals the direct store (rows, shard
//!   digests, `Shard::Verify`); `Shard::Migrate` and `Derived::Compact` preserve
//!   the side-pass hit, while a sharded row change invalidates and is pruned.
//! - `SidePass_Cache_Failed_Batch_Preserves_Marker_Rows_And_Shards`: a failed
//!   batched side-pass publish rolls back rows/shards and leaves the prior
//!   marker valid; a committed batch requires a fresh `Record` to hit.
//! - `SidePass_Cache_Metrics_Summary_And_Hosted_Cache_Counters`: `Summary::Line`,
//!   the process-local `Counters` holder and `Hosted::Cache::Metrics::Shared`
//!   hit/miss/write/pruned counters reflect probe/record/prune decisions.
//! - `MUST` use temporary directories only; no repository store or cache is
//!   touched.

fn Lifecycle_Row(Name:&str, Value:u32) -> Store::Upstream::LifecyclePhase::Type {
	Store::Upstream::LifecyclePhase::Type {
		Name:Name.to_string(),

		Value,

		Origin:String::from("lifecycle.ts:1"),
	}
}

fn Manager(Root:&Path) -> Hosted::Cache::Manager::Manager {
	Hosted::Cache::Manager::Manager::New(
		Root.join("stage-cache"),
		Hosted::Cache::Policy::Struct::Persistent(),
	)
}

fn Snapshot_Of(Store:&Path) -> Snapshot {
	Store::Foundation::Family::Snapshot::Fn(Store).expect("store snapshot")
}

fn Lifecycle_Input(Root:&Path) -> PathBuf {
	Root.join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/services/lifecycle/common/lifecycle.ts",
	)
}

fn Prune_Manager(Root:&Path) -> Hosted::Cache::Manager::Manager {
	Hosted::Cache::Manager::Manager::New(
		Root.join("stage-cache"),
		Hosted::Cache::Policy::Struct::Persistent().With_Limits(
			Hosted::Cache::Limits {
				Temp_Grace:std::time::Duration::ZERO,
				..Default::default()
			},
		),
	)
}

fn Cache_Key(
	Kind:SidePassCache::Kind,
	Input:&str,
) -> Hosted::Cache::Key::Key {
	Hosted::Stage::Cache::Identity::New(
		SidePassCache::Namespace,
		Kind.Name(),
		&Kind.Generator(),
	)
	.With_Input(Input)
	.With_Configuration(&Kind.Configuration_Digest())
	.Key()
	.expect("side-pass cache key")
}

fn Marker_Path(
	Manager:&Hosted::Cache::Manager::Manager,
	Kind:SidePassCache::Kind,
	Input:&str,
) -> PathBuf {
	Manager.Root().join(Cache_Key(Kind, Input).Relative_Path())
}

fn All_Inputs(Root:&Path) -> Vec<(SidePassCache::Kind, String)> {
	SidePassCache::Kind::All()
		.into_iter()
		.map(|Kind| (Kind, Kind.Input_Digest(Root)))
		.collect()
}

fn Inputs_With(
	Root:&Path,
	Kind:SidePassCache::Kind,
	Input:String,
) -> Vec<(SidePassCache::Kind, String)> {
	All_Inputs(Root)
		.into_iter()
		.map(|(Each, Value)| {
			if Each == Kind {
				(Each, Input.clone())
			} else {
				(Each, Value)
			}
		})
		.collect()
}

fn Extension_Row() -> Store::Interface::Extension::Type {
	Store::Interface::Extension::Type {
		ID:String::from("pub.ext"),

		Directory:String::from("ext.a"),

		Publisher:String::from("pub"),

		Name:String::from("ext"),

		Version:String::from("1.0.0"),

		Main:None,

		Browser:None,

		Dependencies:Vec::new(),

		Derivation:String::from("rest:extension-catalog"),
	}
}

#[test]
fn SidePass_Cache_Cold_Warm_Input_Change_And_Removal() {
	let Root = TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "lifecycle");

	let Store = Root.join("Knowledge.redb");

	let Input_File = Lifecycle_Input(&Root);

	std::fs::create_dir_all(Input_File.parent().expect("input parent"))
		.expect("create input directory");

	std::fs::write(&Input_File, b"export enum LifecyclePhase { Starting = 1 }\n")
		.expect("write input");

	let Manager = Manager(&Root);

	let Kind = SidePassCache::Kind::LifecyclePhase;

	let Input0 = Kind.Input_Digest(&Root);

	let Rows0 = vec![Lifecycle_Row("Starting", 1), Lifecycle_Row("Ready", 2)];

	Store::Upstream::LifecyclePhase::Write(&Store, &Rows0).expect("write rows");

	// Cold probe: no marker yet.
	{
		let Snap = Snapshot_Of(&Store);

		let Decision = SidePassCache::Probe(&Manager, &Root, Kind, &Input0, Some(&Snap));

		assert!(!Decision.Is_Hit());

		assert_eq!(Decision.Why(), Why_Rebuilt::Cold);
	}

	// Record the semantic output; the warm probe hits and leaves the table untouched.
	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(&Manager, &Root, Kind, &Input0, Some(&Snap), None));
	}

	let Digest0 = Store::Foundation::Family::Table_Digest::Fn(&Store, "LifecyclePhase")
		.expect("table digest");

	{
		let Snap = Snapshot_Of(&Store);

		let Decision = SidePassCache::Probe(&Manager, &Root, Kind, &Input0, Some(&Snap));

		assert!(Decision.Is_Hit(), "warm probe hits: {:?}", Decision.Why());

		assert_eq!(Decision.Why(), Why_Rebuilt::Current);
	}

	assert_eq!(
		Store::Foundation::Family::Table_Digest::Fn(&Store, "LifecyclePhase")
			.expect("table digest"),
		Digest0,
		"a cache hit leaves the table digest unchanged"
	);

	assert_eq!(
		Store::Upstream::LifecyclePhase::Read(&Store).expect("read rows"),
		Rows0,
		"a cache hit leaves the rows unchanged"
	);

	// Input change: semantic input digest changes and the marker misses.
	std::fs::write(&Input_File, b"export enum LifecyclePhase { Starting = 1, Ready = 3 }\n")
		.expect("change input");

	let Input1 = Kind.Input_Digest(&Root);

	assert_ne!(Input1, Input0);

	{
		let Snap = Snapshot_Of(&Store);

		let Decision = SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap));

		assert!(!Decision.Is_Hit());

		assert_eq!(Decision.Why(), Why_Rebuilt::Input_Changed);
	}

	let Rows1 = vec![Lifecycle_Row("Starting", 1), Lifecycle_Row("Ready", 3)];

	Store::Upstream::LifecyclePhase::Write(&Store, &Rows1).expect("write changed rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(&Manager, &Root, Kind, &Input1, Some(&Snap), None));
	}

	// Output removal: clearing the table changes the output digest and misses.
	Store::Upstream::LifecyclePhase::Write(&Store, &[]).expect("clear rows");

	{
		let Snap = Snapshot_Of(&Store);

		let Decision = SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap));

		assert!(!Decision.Is_Hit());

		assert_eq!(Decision.Why(), Why_Rebuilt::Output_Changed);
	}

	// Restoring the exact rows makes the existing marker a hit again.
	Store::Upstream::LifecyclePhase::Write(&Store, &Rows1).expect("restore rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap)).Is_Hit());
	}

	// Input removal: a missing input changes the semantic digest and misses.
	std::fs::remove_file(&Input_File).expect("remove input");

	let Input_Missing = Kind.Input_Digest(&Root);

	assert_ne!(Input_Missing, Input1);

	{
		let Snap = Snapshot_Of(&Store);

		let Decision = SidePassCache::Probe(&Manager, &Root, Kind, &Input_Missing, Some(&Snap));

		assert!(!Decision.Is_Hit());

		assert_eq!(Decision.Why(), Why_Rebuilt::Input_Changed);
	}

	// Recreating the same input returns to the recorded input digest and hits.
	std::fs::write(&Input_File, b"export enum LifecyclePhase { Starting = 1, Ready = 3 }\n")
		.expect("recreate input");

	assert_eq!(Kind.Input_Digest(&Root), Input1);

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap)).Is_Hit());
	}

	// Store removal: without a snapshot the recorded output is missing and misses.
	std::fs::remove_file(&Store).expect("remove store");

	{
		let Decision = SidePassCache::Probe(&Manager, &Root, Kind, &Input1, None);

		assert!(!Decision.Is_Hit());

		assert_eq!(Decision.Why(), Why_Rebuilt::Output_Missing);
	}

	// Rewriting the same rows recreates the current output and the marker hits.
	Store::Upstream::LifecyclePhase::Write(&Store, &Rows1).expect("rewrite rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap)).Is_Hit());
	}

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SidePass_Cache_Catalog_Surfaces_Object_Roundtrip() {
	let Root = TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "catalog");

	let Store = Root.join("Knowledge.redb");

	let Extension = Root
		.join("Dependency/Microsoft/Dependency/Editor/extensions/ext.a");

	std::fs::create_dir_all(&Extension).expect("create extension directory");

	std::fs::write(
		Extension.join("package.json"),
		b"{\"name\":\"ext\",\"publisher\":\"pub\",\"version\":\"1.0.0\"}",
	)
	.expect("write manifest");

	let Manager = Manager(&Root);

	let Kind = SidePassCache::Kind::ExtensionCatalog;

	let Input = Kind.Input_Digest(&Root);

	let Row = Store::Interface::Extension::Type {
		ID:String::from("pub.ext"),

		Directory:String::from("ext.a"),

		Publisher:String::from("pub"),

		Name:String::from("ext"),

		Version:String::from("1.0.0"),

		Main:None,

		Browser:None,

		Dependencies:Vec::new(),

		Derivation:String::from("rest:extension-catalog"),
	};

	Store::Interface::Extension::Write(&Store, &[Row]).expect("write extension");

	let Surfaces:Vec<Store::Inventory::Surface::Type> = Vec::new();

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,
			&Root,
			Kind,
			&Input,
			Some(&Snap),
			Some(&Surfaces),
		));
	}

	let Decision = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
	};

	assert!(Decision.Is_Hit(), "catalog warm probe hits: {:?}", Decision.Why());

	assert_eq!(
		SidePassCache::Cached_Surfaces(&Manager, Decision.Outputs()),
		Some(Surfaces.clone()),
		"the cached contribution surfaces round-trip"
	);

	let Surfaces_Output = Decision
		.Outputs()
		.iter()
		.find(|Each| Each.At == SidePassCache::Catalog_Surfaces_At)
		.expect("surfaces output row");

	let Object = Manager
		.Root()
		.join("objects")
		.join(&Surfaces_Output.Digest);

	assert!(Object.is_file(), "the surfaces section object exists");

	std::fs::remove_file(&Object).expect("delete surfaces object");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss = SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit(), "a missing surfaces object is a miss");

		assert_eq!(Miss.Why(), Why_Rebuilt::Output_Missing);
	}

	// Re-record restores the object and the warm hit.
	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,
			&Root,
			Kind,
			&Input,
			Some(&Snap),
			Some(&Surfaces),
		));
	}

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap)).Is_Hit());
	}

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SidePass_Cache_VSCodeSchema_File_Output_Removal() {
	let Root = TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "vscode-schema");

	let Store = Root.join("Knowledge.redb");

	let Editor = Root.join("Dependency/Microsoft/Dependency/Editor");

	for Relative in [
		"src/vs/editor/common/services/languageFeatures.ts",
		"src/vs/workbench/api/common/extHost.api.impl.ts",
		"src/vs/workbench/api/common/extHost.protocol.ts",
		"src/vscode-dts/vscode.d.ts",
	] {
		let At = Editor.join(Relative);

		std::fs::create_dir_all(At.parent().expect("editor file parent"))
			.expect("create editor directory");

		std::fs::write(&At, Relative.as_bytes()).expect("write editor input");
	}

	let API_File = Root.join(SidePassCache::VSCode_API_Output);

	let Dts_File = Root.join(SidePassCache::VSCode_Dts_Output);

	for File in [&API_File, &Dts_File] {
		std::fs::create_dir_all(File.parent().expect("generated parent"))
			.expect("create generated directory");

		std::fs::write(File, b"generated").expect("write generated output");
	}

	// Create an empty store so the output snapshot exists.
	Store::Upstream::VSCodeDTS::Write(&Store, &[]).expect("create store");

	let Manager = Manager(&Root);

	let Kind = SidePassCache::Kind::VSCodeSchema;

	let Input = Kind.Input_Digest(&Root);

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(&Manager, &Root, Kind, &Input, Some(&Snap), None));
	}

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap)).Is_Hit());
	}

	std::fs::remove_file(&API_File).expect("delete generated API file");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss = SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit(), "a missing generated file is a miss");

		assert_eq!(Miss.Why(), Why_Rebuilt::Output_Missing);
	}

	std::fs::write(&API_File, b"generated").expect("restore generated API file");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap)).Is_Hit());
	}

	let _ = std::fs::remove_dir_all(&Root);
}
