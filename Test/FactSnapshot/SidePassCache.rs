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
//!   records its contribution surfaces as a content-addressed section object; a
//!   hit decodes the same surfaces, and deleting the object turns the next
//!   probe into `Output_Missing` until re-recorded.
//! - `SidePass_Cache_VSCodeSchema_File_Output_Removal`: VSCodeSchema output
//!   digest covers its generated files; deleting one file misses until the file
//!   is restored.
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
//!   digests, `Shard::Verify`); `Shard::Migrate` and `Derived::Compact`
//!   preserve the side-pass hit, while a sharded row change invalidates and is
//!   pruned.
//! - `SidePass_Cache_Failed_Batch_Preserves_Marker_Rows_And_Shards`: a failed
//!   batched side-pass publish rolls back rows/shards and leaves the prior
//!   marker valid; a committed batch requires a fresh `Record` to hit.
//! - `SidePass_Cache_Metrics_Summary_And_Hosted_Cache_Counters`:
//!   `Summary::Line`, the process-local `Counters` holder and
//!   `Hosted::Cache::Metrics::Shared` hit/miss/write/pruned counters reflect
//!   probe/record/prune decisions.
//! - `SidePass_Cache_Record_Stage_Hit_Emits_Zero_Summary`: a whole-stage Fact
//!   cache hit records a fresh zero summary instead of retaining a stale one.
//! - `SidePass_Cache_Prune_Evicts_Stale_Generator_And_Configuration_Markers`:
//!   stale generator/configuration identities miss with
//!   `Generator_Changed`/`Configuration_Changed` and prune evicts them.
//! - `SidePass_Cache_Prune_Sweeps_Orphan_Objects_And_Keeps_Foreign_Namespaces`:
//!   re-recording different surfaces sweeps the replaced object, prune sweeps
//!   standalone orphan objects, and foreign namespace markers/objects and
//!   colliding foreign names survive prune, kind invalidation and full
//!   invalidation.
//! - `SidePass_Cache_Unaffected_By_Sharded_FactCache_Migration_And_Compaction`:
//!   sharded fact-cache legacy migration, prune and compaction leave the
//!   side-pass marker, entries and stage-cache root untouched.
//! - `SidePass_Cache_Store_Shard_Migration_Seal_And_Schema_Audit`:
//!   unsealed-store shard migration, shard manifest tamper/reseal and
//!   `Seal::All` preserve the side-pass hit because the marker verifies family
//!   tables, not manifests.
//! - `SidePass_Cache_Rejects_Foreign_Stage_And_Current_Key_Stale_Payload`: a
//!   marker with the right slot/identity but a foreign `Stage` is rejected as a
//!   miss and pruned; a current-key payload with a stale generator is rejected
//!   and pruned even without a store snapshot; `Record` heals both.
//! - `SidePass_Cache_Prune_Validates_Marker_Outputs_And_Envelope_Identity`:
//!   empty outputs, wrong output selector, wrong output digest and a stale
//!   envelope key over a current payload all miss and are evicted by prune;
//!   `Record` heals each.
//! - `SidePass_Cache_Prune_Partial_Inputs_Keep_Unlisted_Kinds`: prune with an
//!   empty or partial current-input set still evicts removed kinds but keeps
//!   valid-kind markers; supplying a stale input then evicts the marker.
//! - `SidePass_Cache_Prune_Respects_Active_Lease_And_Evicts_After_Release`: a
//!   stale-input marker under an active slot lease survives prune (Probe
//!   reports `Input_Changed`), and after lease release prune evicts it and
//!   `Record` heals it.
//! - `MUST` use temporary directories only; no repository store or cache is
//!   touched.

fn Lifecycle_Row(
	Name: &str,

	Value: u32,
) -> Store::Upstream::LifecyclePhase::Type {

	Store::Upstream::LifecyclePhase::Type {
		Name: Name.to_string(),

		Value,

		Origin: String::from("lifecycle.ts:1"),
	}
}

fn Manager(Root: &Path) -> Hosted::Cache::Manager::Manager {

	Hosted::Cache::Manager::Manager::New(
		Root.join("stage-cache"),

		Hosted::Cache::Policy::CachePolicyRow::Persistent(),
	)
}

fn Snapshot_Of(Store: &Path) -> Snapshot {

	Store::Foundation::Family::Snapshot::Fn(Store).expect("store snapshot")
}

fn Lifecycle_Input(Root: &Path) -> PathBuf {

	Root.join(
		"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/services/lifecycle/common/lifecycle.ts",
	)
}

fn Prune_Manager(Root: &Path) -> Hosted::Cache::Manager::Manager {

	Hosted::Cache::Manager::Manager::New(
		Root.join("stage-cache"),

		Hosted::Cache::Policy::CachePolicyRow::Persistent().With_Limits(
			Hosted::Cache::Limits {
				Temp_Grace: std::time::Duration::ZERO,
				..Default::default()
			},
		),
	)
}

fn Cache_Key(
	Kind: SidePassCache::Kind,

	Input: &str,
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
	Manager: &Hosted::Cache::Manager::Manager,

	Kind: SidePassCache::Kind,

	Input: &str,
) -> PathBuf {

	Manager.Root().join(Cache_Key(Kind, Input).Relative_Path())
}

fn All_Inputs(Root: &Path) -> Vec<(SidePassCache::Kind, String)> {

	SidePassCache::Kind::All()
		.into_iter()
		.map(|Kind| (Kind, Kind.Input_Digest(Root)))
		.collect()
}

fn Inputs_With(
	Root: &Path,

	Kind: SidePassCache::Kind,

	Input: String,
) -> Vec<(SidePassCache::Kind, String)> {

	All_Inputs(Root)
		.into_iter()
		.map(
			|(Each, Value)| {
				if Each == Kind { (Each, Input.clone()) } else { (Each, Value) }
			},
		)
		.collect()
}

fn Extension_Row() -> Store::Interface::Extension::Type {

	Store::Interface::Extension::Type {
		ID: String::from("pub.ext"),

		Directory: String::from("ext.a"),

		Publisher: String::from("pub"),

		Name: String::from("ext"),

		Version: String::from("1.0.0"),

		Main: None,

		Browser: None,

		Dependencies: Vec::new(),

		Derivation: String::from("rest:extension-catalog"),
	}
}

fn Surface_Row() -> Store::Inventory::Surface::Type {

	Store::Inventory::Surface::Type {
		ID: String::from("RendererMain/registerChannel/surface.demo"),

		Plane: String::from("RendererMain"),

		Mechanism: String::from("registerChannel"),

		Key: String::from("surface.demo"),

		Method: String::new(),

		Signature: String::new(),

		Owner: String::from("test"),

		Provider: String::from("Native"),

		Source: String::from("test:1"),

		Status: String::from("Derived"),

		Derivation: String::from("test"),
	}
}

#[test]
fn SidePass_Cache_Cold_Warm_Input_Change_And_Removal() {

	let Root =
		TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "lifecycle");

	let Store = Root.join("Knowledge.redb");

	let Input_File = Lifecycle_Input(&Root);

	std::fs::create_dir_all(Input_File.parent().expect("input parent"))
		.expect("create input directory");

	std::fs::write(
		&Input_File,

		b"export enum LifecyclePhase { Starting = 1 }\n",
	)
	.expect("write input");

	let Manager = Manager(&Root);

	let Kind = SidePassCache::Kind::LifecyclePhase;

	let Input0 = Kind.Input_Digest(&Root);

	let Rows0 = vec![Lifecycle_Row("Starting", 1), Lifecycle_Row("Ready", 2)];

	Store::Upstream::LifecyclePhase::Write(&Store, &Rows0).expect("write rows");

	// Cold probe: no marker yet.
	{
		let Snap = Snapshot_Of(&Store);

		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input0, Some(&Snap));

		assert!(!Decision.Is_Hit());

		assert_eq!(Decision.Why(), Why_Rebuilt::Cold);
	}

	// Record the semantic output; the warm probe hits and leaves the table
	// untouched.
	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input0,

			Some(&Snap),

			None
		));
	}

	let Digest0 =
		Store::Foundation::Family::Table_Digest::Fn(&Store, "LifecyclePhase")
			.expect("table digest");

	{
		let Snap = Snapshot_Of(&Store);

		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input0, Some(&Snap));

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
	std::fs::write(
		&Input_File,

		b"export enum LifecyclePhase { Starting = 1, Ready = 3 }\n",
	)
	.expect("change input");

	let Input1 = Kind.Input_Digest(&Root);

	assert_ne!(Input1, Input0);

	{
		let Snap = Snapshot_Of(&Store);

		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap));

		assert!(!Decision.Is_Hit());

		assert_eq!(Decision.Why(), Why_Rebuilt::Input_Changed);
	}

	let Rows1 = vec![Lifecycle_Row("Starting", 1), Lifecycle_Row("Ready", 3)];

	Store::Upstream::LifecyclePhase::Write(&Store, &Rows1)
		.expect("write changed rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input1,

			Some(&Snap),

			None
		));
	}

	// Output removal: clearing the table changes the output digest and misses.
	Store::Upstream::LifecyclePhase::Write(&Store, &[]).expect("clear rows");

	{
		let Snap = Snapshot_Of(&Store);

		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap));

		assert!(!Decision.Is_Hit());

		assert_eq!(Decision.Why(), Why_Rebuilt::Output_Changed);
	}

	// Restoring the exact rows makes the existing marker a hit again.
	Store::Upstream::LifecyclePhase::Write(&Store, &Rows1)
		.expect("restore rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap))
				.Is_Hit()
		);
	}

	// Input removal: a missing input changes the semantic digest and misses.
	std::fs::remove_file(&Input_File).expect("remove input");

	let Input_Missing = Kind.Input_Digest(&Root);

	assert_ne!(Input_Missing, Input1);

	{
		let Snap = Snapshot_Of(&Store);

		let Decision = SidePassCache::Probe(
			&Manager,

			&Root,

			Kind,

			&Input_Missing,

			Some(&Snap),
		);

		assert!(!Decision.Is_Hit());

		assert_eq!(Decision.Why(), Why_Rebuilt::Input_Changed);
	}

	// Recreating the same input returns to the recorded input digest and hits.
	std::fs::write(
		&Input_File,

		b"export enum LifecyclePhase { Starting = 1, Ready = 3 }\n",
	)
	.expect("recreate input");

	assert_eq!(Kind.Input_Digest(&Root), Input1);

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap))
				.Is_Hit()
		);
	}

	// Store removal: without a snapshot the recorded output is missing and
	// misses.
	std::fs::remove_file(&Store).expect("remove store");

	{
		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, None);

		assert!(!Decision.Is_Hit());

		assert_eq!(Decision.Why(), Why_Rebuilt::Output_Missing);
	}

	// Rewriting the same rows recreates the current output and the marker hits.
	Store::Upstream::LifecyclePhase::Write(&Store, &Rows1)
		.expect("rewrite rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap))
				.Is_Hit()
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SidePass_Cache_Catalog_Surfaces_Object_Roundtrip() {

	let Root = TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "catalog");

	let Store = Root.join("Knowledge.redb");

	let Extension =
		Root.join("Dependency/Microsoft/Dependency/Editor/extensions/ext.a");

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
		ID: String::from("pub.ext"),

		Directory: String::from("ext.a"),

		Publisher: String::from("pub"),

		Name: String::from("ext"),

		Version: String::from("1.0.0"),

		Main: None,

		Browser: None,

		Dependencies: Vec::new(),

		Derivation: String::from("rest:extension-catalog"),
	};

	Store::Interface::Extension::Write(&Store, &[Row])
		.expect("write extension");

	let Surfaces: Vec<Store::Inventory::Surface::Type> = Vec::new();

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

	let Object = Manager.Root().join("objects").join(&Surfaces_Output.Digest);

	assert!(Object.is_file(), "the surfaces section object exists");

	std::fs::remove_file(&Object).expect("delete surfaces object");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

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

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SidePass_Cache_VSCodeSchema_File_Output_Removal() {

	let Root =
		TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "vscode-schema");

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

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));
	}

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	std::fs::remove_file(&API_File).expect("delete generated API file");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit(), "a missing generated file is a miss");

		assert_eq!(Miss.Why(), Why_Rebuilt::Output_Missing);
	}

	// Prune evicts the marker for a missing generated file; re-record heals.
	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, Input.clone()),

			Some(&Snap),
		)
	};

	assert!(
		Report.Dead >= 1,

		"missing generated file evicts marker: {Report:?}"
	);

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Cold);
	}

	std::fs::write(&API_File, b"generated")
		.expect("restore generated API file");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SidePass_Cache_Prune_Evicts_Removed_Stale_And_Corrupt_Markers() {

	let Root = TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "prune");

	let Store = Root.join("Knowledge.redb");

	let Input_File = Lifecycle_Input(&Root);

	std::fs::create_dir_all(Input_File.parent().expect("input parent"))
		.expect("create input directory");

	std::fs::write(
		&Input_File,

		b"export enum LifecyclePhase { Starting = 1 }\n",
	)
	.expect("write input");

	let Manager = Prune_Manager(&Root);

	let Kind = SidePassCache::Kind::LifecyclePhase;

	let Input0 = Kind.Input_Digest(&Root);

	let Rows0 = vec![Lifecycle_Row("Starting", 1), Lifecycle_Row("Ready", 2)];

	Store::Upstream::LifecyclePhase::Write(&Store, &Rows0).expect("write rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input0,

			Some(&Snap),

			None
		));
	}

	let Foreign = Hosted::Cache::Key::Key::Of(
		"other-stage",

		"keep",

		"producer",

		"source",
	)
	.expect("foreign key");

	Manager
		.Write(&Foreign, &serde_json::json!({"keep":true}))
		.expect("write foreign entry");

	let Removed = Hosted::Cache::Key::Key::Of(
		SidePassCache::Namespace,

		"removedKind",

		"producer",

		"source",
	)
	.expect("removed key");

	Manager
		.Write(&Removed, &serde_json::json!({"bogus":true}))
		.expect("write removed kind entry");

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(&Manager, &Root, &All_Inputs(&Root), Some(&Snap))
	};

	assert!(Report.Dead >= 1, "removed kind is dead: {Report:?}");

	assert!(Manager.Entries().iter().all(|Entry| {
		!(Entry.Namespace == SidePassCache::Namespace
			&& Entry.Name == "removedKind")
	}));

	assert!(Manager.Entries().iter().any(|Entry| {
		Entry.Namespace == "other-stage" && Entry.Name == "keep"
	}));

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input0, Some(&Snap))
				.Is_Hit(),

			"valid marker survives prune"
		);
	}

	std::fs::write(
		&Input_File,

		b"export enum LifecyclePhase { Starting = 1, Ready = 3 }\n",
	)
	.expect("change input");

	let Input1 = Kind.Input_Digest(&Root);

	assert_ne!(Input1, Input0);

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, Input1.clone()),

			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "stale input marker is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(
			Miss.Why(),

			Why_Rebuilt::Cold,

			"pruned stale marker is gone"
		);
	}

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input1,

			Some(&Snap),

			None
		));
	}

	let Rows1 = vec![Lifecycle_Row("Starting", 1), Lifecycle_Row("Ready", 3)];

	Store::Upstream::LifecyclePhase::Write(&Store, &Rows1)
		.expect("write changed rows");

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, Input1.clone()),

			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "stale output marker is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input1,

			Some(&Snap),

			None
		));
	}

	Store::Upstream::LifecyclePhase::Write(&Store, &Rows0)
		.expect("write other rows");

	let Report = SidePassCache::Prune(
		&Manager,

		&Root,

		&Inputs_With(&Root, Kind, Input1.clone()),

		None,
	);

	assert_eq!(
		Report.Dead, 0,

		"a missing snapshot keeps input-current markers"
	);

	Store::Upstream::LifecyclePhase::Write(&Store, &Rows1)
		.expect("restore rows");

	let Key = Cache_Key(Kind, &Input1);

	Manager
		.Write(&Key, &serde_json::json!({"corrupt":true}))
		.expect("write corrupt payload");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Cold);
	}

	// A fresh record heals a corrupt marker payload directly.
	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input1,

			Some(&Snap),

			None
		));

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap))
				.Is_Hit()
		);
	}

	Manager
		.Write(&Key, &serde_json::json!({"corrupt":true}))
		.expect("rewrite corrupt payload");

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, Input1.clone()),

			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "corrupt marker payload is dead: {Report:?}");

	let Stale = Hosted::Stage::Cache::Marker {
		Schema: String::from("land.stage-cache/0"),

		Stage: String::from("Rest.Fact.SidePass"),

		Generator: Kind.Generator(),

		Input_Digest: Input1.clone(),

		Configuration_Digest: Kind.Configuration_Digest(),

		Output_Digest: String::new(),

		Outputs: Vec::new(),
	};

	Manager.Write(&Key, &Stale).expect("write stale schema marker");

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, Input1.clone()),

			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "stale owner/schema marker is dead: {Report:?}");

	std::fs::write(Marker_Path(&Manager, Kind, &Input1), b"not a cache entry")
		.expect("corrupt marker envelope");

	// A fresh record also overwrites and heals a corrupt marker envelope.
	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Cold);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input1,

			Some(&Snap),

			None
		));

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap))
				.Is_Hit()
		);
	}

	std::fs::write(Marker_Path(&Manager, Kind, &Input1), b"not a cache entry")
		.expect("rewrite corrupt marker envelope");

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, Input1.clone()),

			Some(&Snap),
		)
	};

	assert!(
		Report.Corrupt_Removed >= 1,

		"corrupt envelope removed: {Report:?}"
	);

	assert!(!Marker_Path(&Manager, Kind, &Input1).is_file());

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input1,

			Some(&Snap),

			None
		));
	}

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap))
				.Is_Hit()
		);
	}

	assert!(Manager.Entries().iter().any(|Entry| {
		Entry.Namespace == "other-stage" && Entry.Name == "keep"
	}));

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SidePass_Cache_Prune_Sweeps_Orphaned_Catalog_Object_And_Invalidate_Hooks() {

	let Root =
		TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "catalog-prune");

	let Store = Root.join("Knowledge.redb");

	let Extension =
		Root.join("Dependency/Microsoft/Dependency/Editor/extensions/ext.a");

	std::fs::create_dir_all(&Extension).expect("create extension directory");

	std::fs::write(
		Extension.join("package.json"),

		b"{\"name\":\"ext\",\"publisher\":\"pub\",\"version\":\"1.0.0\"}",
	)
	.expect("write manifest");

	let Manager = Prune_Manager(&Root);

	let Kind = SidePassCache::Kind::ExtensionCatalog;

	let Input = Kind.Input_Digest(&Root);

	Store::Interface::Extension::Write(&Store, &[Extension_Row()])
		.expect("write extension");

	let Surfaces: Vec<Store::Inventory::Surface::Type> = Vec::new();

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

	let Digest = Decision
		.Outputs()
		.iter()
		.find(|Each| Each.At == SidePassCache::Catalog_Surfaces_At)
		.expect("surfaces row")
		.Digest
		.clone();

	let Object = Manager.Root().join("objects").join(&Digest);

	assert!(Object.is_file());

	std::fs::write(&Object, b"corrupt").expect("corrupt surfaces object");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Output_Missing);
	}

	// Prune evicts the marker whose cached surfaces object is corrupt and
	// sweeps the unreferenced corrupt object.
	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(&Manager, &Root, &All_Inputs(&Root), Some(&Snap))
	};

	assert!(
		Report.Dead >= 1,

		"corrupt surfaces object evicts marker: {Report:?}"
	);

	assert!(!Object.is_file(), "corrupt surfaces object swept");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Cold);
	}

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

		let Hit =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(Hit.Is_Hit(), "re-record heals the corrupt object");

		assert_eq!(
			SidePassCache::Cached_Surfaces(&Manager, Hit.Outputs()),

			Some(Surfaces.clone())
		);
	}

	// Catalog output shape validation: dropping the surfaces output row misses,
	// is evicted by prune, and is healed by a fresh record.
	let Catalog_Outputs = {
		let Snap = Snapshot_Of(&Store);

		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(Decision.Is_Hit());

		Decision.Outputs().to_vec()
	};

	let Rows_Only = vec![
		Catalog_Outputs
			.iter()
			.find(|Each| Each.At == Kind.Output_At())
			.expect("rows output")
			.clone(),
	];

	let Missing_Surfaces = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: SidePassCache::Stage.to_string(),

		Generator: Kind.Generator(),

		Input_Digest: Input.clone(),

		Configuration_Digest: Kind.Configuration_Digest(),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Rows_Only),

		Outputs: Rows_Only,
	};

	Manager
		.Write(&Cache_Key(Kind, &Input), &Missing_Surfaces)
		.expect("write missing surfaces marker");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Output_Missing);
	}

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(&Manager, &Root, &All_Inputs(&Root), Some(&Snap))
	};

	assert!(
		Report.Dead >= 1,

		"catalog marker missing surfaces row is dead: {Report:?}"
	);

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Cold);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			Some(&Surfaces),
		));

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	Store::Interface::Extension::Write(&Store, &[]).expect("clear extensions");

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(&Manager, &Root, &All_Inputs(&Root), Some(&Snap))
	};

	assert!(Report.Dead >= 1, "stale catalog marker is dead: {Report:?}");

	assert!(
		Report.Objects_Removed >= 1,

		"orphaned surfaces object swept: {Report:?}"
	);

	assert!(!Object.is_file(), "orphaned cached surfaces object removed");

	Store::Interface::Extension::Write(&Store, &[Extension_Row()])
		.expect("restore extensions");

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

	let Lifecycle = SidePassCache::Kind::LifecyclePhase;

	let Lifecycle_File = Lifecycle_Input(&Root);

	std::fs::create_dir_all(Lifecycle_File.parent().expect("lifecycle parent"))
		.expect("create lifecycle directory");

	std::fs::write(
		&Lifecycle_File,

		b"export enum LifecyclePhase { Starting = 1 }\n",
	)
	.expect("write lifecycle input");

	Store::Upstream::LifecyclePhase::Write(
		&Store,

		&[Lifecycle_Row("Starting", 1)],
	)
	.expect("write lifecycle rows");

	let Lifecycle_Digest = Lifecycle.Input_Digest(&Root);

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Lifecycle,

			&Lifecycle_Digest,

			Some(&Snap),

			None,
		));
	}

	let Object2 = {
		let Snap = Snapshot_Of(&Store);

		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(Decision.Is_Hit());

		Manager.Root().join("objects").join(
			Decision
				.Outputs()
				.iter()
				.find(|Each| Each.At == SidePassCache::Catalog_Surfaces_At)
				.expect("surfaces row")
				.Digest
				.clone(),
		)
	};

	assert!(Object2.is_file());

	let Report = SidePassCache::Invalidate_Kind(&Manager, Lifecycle);

	assert!(Report.Dead >= 1);

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			!SidePassCache::Probe(
				&Manager,

				&Root,

				Lifecycle,

				&Lifecycle_Digest,

				Some(&Snap)
			)
			.Is_Hit()
		);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	assert!(
		Object2.is_file(),

		"kind invalidation keeps the other kind's object"
	);

	let Report = SidePassCache::Invalidate(&Manager);

	assert!(Report.Dead >= 1);

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			!SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	assert!(!Object2.is_file(), "invalidate sweeps unreferenced cached object");

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SidePass_Cache_Shard_Migration_Compaction_And_Sharded_Store_Equivalence() {

	let Dir = TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "shards");

	let Direct_Root = Dir.join("direct");

	let Sharded_Root = Dir.join("sharded");

	std::fs::create_dir_all(&Direct_Root).expect("direct root");

	std::fs::create_dir_all(&Sharded_Root).expect("sharded root");

	for Root in [&Direct_Root, &Sharded_Root] {
		let Input_File = Lifecycle_Input(Root);

		std::fs::create_dir_all(Input_File.parent().expect("input parent"))
			.expect("create input directory");

		std::fs::write(
			&Input_File,

			b"export enum LifecyclePhase { Starting = 1 }\n",
		)
		.expect("write input");
	}

	let Direct = Direct_Root.join("Knowledge.redb");

	let Sharded = Sharded_Root.join("Knowledge.redb");

	let Rows0 = vec![Lifecycle_Row("Starting", 1), Lifecycle_Row("Ready", 2)];

	Store::Upstream::LifecyclePhase::Write(&Direct, &Rows0)
		.expect("direct rows");

	let Shard = Shard::Upstream;

	Store::Shard::Publish::Group::Fn(&Sharded, &[Shard], || {
		Store::Upstream::LifecyclePhase::Write(&Sharded, &Rows0)
	})
	.expect("sharded rows");

	Store::Shard::Seal::All::Fn(&Direct).expect("seal direct");

	Store::Shard::Seal::All::Fn(&Sharded).expect("seal sharded");

	for Each in Store::Shard::All::Fn() {
		assert_eq!(
			Store::Shard::Digest::Fn(&Direct, Each).expect("direct digest"),

			Store::Shard::Digest::Fn(&Sharded, Each).expect("sharded digest")
		);
	}

	assert!(
		Store::Shard::Verify::Fn(&Direct).expect("verify direct").is_empty()
	);

	assert!(
		Store::Shard::Verify::Fn(&Sharded).expect("verify sharded").is_empty()
	);

	assert_eq!(
		Store::Upstream::LifecyclePhase::Read(&Direct).expect("read direct"),

		Store::Upstream::LifecyclePhase::Read(&Sharded).expect("read sharded")
	);

	let Kind = SidePassCache::Kind::LifecyclePhase;

	let Direct_Input = Kind.Input_Digest(&Direct_Root);

	let Sharded_Input = Kind.Input_Digest(&Sharded_Root);

	let Direct_Manager = Manager(&Direct_Root);

	let Sharded_Manager = Manager(&Sharded_Root);

	{
		let Snap = Snapshot_Of(&Direct);

		assert!(SidePassCache::Record(
			&Direct_Manager,

			&Direct_Root,

			Kind,

			&Direct_Input,

			Some(&Snap),

			None
		));
	}

	{
		let Snap = Snapshot_Of(&Sharded);

		assert!(SidePassCache::Record(
			&Sharded_Manager,

			&Sharded_Root,

			Kind,

			&Sharded_Input,

			Some(&Snap),

			None
		));
	}

	let Direct_Outputs = {
		let Snap = Snapshot_Of(&Direct);

		let Decision = SidePassCache::Probe(
			&Direct_Manager,

			&Direct_Root,

			Kind,

			&Direct_Input,

			Some(&Snap),
		);

		assert!(Decision.Is_Hit());

		Decision.Outputs().to_vec()
	};

	let Sharded_Outputs = {
		let Snap = Snapshot_Of(&Sharded);

		let Decision = SidePassCache::Probe(
			&Sharded_Manager,

			&Sharded_Root,

			Kind,

			&Sharded_Input,

			Some(&Snap),
		);

		assert!(Decision.Is_Hit());

		Decision.Outputs().to_vec()
	};

	assert_eq!(
		Direct_Outputs, Sharded_Outputs,

		"sharded and direct stores record equal side-pass outputs"
	);

	let Report = {
		let Snap = Snapshot_Of(&Direct);

		SidePassCache::Prune(
			&Direct_Manager,

			&Direct_Root,

			&Inputs_With(&Direct_Root, Kind, Direct_Input.clone()),

			Some(&Snap),
		)
	};

	assert_eq!(Report.Dead, 0, "direct valid marker is kept by prune");

	assert_eq!(Store::Shard::Migrate::Fn(&Direct).expect("migrate"), 0);

	let _ = Store::Derived::Compact::Fn(&Direct).expect("compact");

	Store::Shard::Seal::All::Fn(&Direct).expect("reseal direct");

	assert!(
		Store::Shard::Verify::Fn(&Direct).expect("verify migrated").is_empty()
	);

	{
		let Snap = Snapshot_Of(&Direct);

		assert!(
			SidePassCache::Probe(
				&Direct_Manager,

				&Direct_Root,

				Kind,

				&Direct_Input,

				Some(&Snap)
			)
			.Is_Hit(),

			"shard migration/compaction preserves the side-pass hit"
		);
	}

	let Rows1 = vec![Lifecycle_Row("Starting", 1), Lifecycle_Row("Ready", 3)];

	Store::Shard::Publish::Fn(&Sharded, Shard, || {
		Store::Upstream::LifecyclePhase::Write(&Sharded, &Rows1)
	})
	.expect("sharded change");

	assert!(
		Store::Shard::Verify::Fn(&Sharded).expect("verify changed").is_empty()
	);

	{
		let Snap = Snapshot_Of(&Sharded);

		let Miss = SidePassCache::Probe(
			&Sharded_Manager,

			&Sharded_Root,

			Kind,

			&Sharded_Input,

			Some(&Snap),
		);

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Output_Changed);
	}

	let Report = {
		let Snap = Snapshot_Of(&Sharded);

		SidePassCache::Prune(
			&Sharded_Manager,

			&Sharded_Root,

			&Inputs_With(&Sharded_Root, Kind, Sharded_Input.clone()),

			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "changed shard table evicts stale marker");

	{
		let Snap = Snapshot_Of(&Sharded);

		let Miss = SidePassCache::Probe(
			&Sharded_Manager,

			&Sharded_Root,

			Kind,

			&Sharded_Input,

			Some(&Snap),
		);

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Cold);
	}

	Store::Shard::Publish::Fn(&Sharded, Shard, || {
		Store::Upstream::LifecyclePhase::Write(&Sharded, &Rows0)
	})
	.expect("sharded restore");

	{
		let Snap = Snapshot_Of(&Sharded);

		assert!(SidePassCache::Record(
			&Sharded_Manager,

			&Sharded_Root,

			Kind,

			&Sharded_Input,

			Some(&Snap),

			None
		));

		assert!(
			SidePassCache::Probe(
				&Sharded_Manager,

				&Sharded_Root,

				Kind,

				&Sharded_Input,

				Some(&Snap)
			)
			.Is_Hit()
		);
	}

	assert!(
		Store::Shard::Verify::Fn(&Sharded).expect("verify restored").is_empty()
	);

	assert_eq!(
		Store::Shard::Digest::Fn(&Direct, Shard).expect("direct digest"),

		Store::Shard::Digest::Fn(&Sharded, Shard).expect("sharded digest")
	);

	let _ = std::fs::remove_dir_all(&Dir);
}

#[test]
fn SidePass_Cache_Failed_Batch_Preserves_Marker_Rows_And_Shards() {

	let Root = TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "atomic");

	let Store = Root.join("Knowledge.redb");

	let Input_File = Lifecycle_Input(&Root);

	std::fs::create_dir_all(Input_File.parent().expect("input parent"))
		.expect("create input directory");

	std::fs::write(
		&Input_File,

		b"export enum LifecyclePhase { Starting = 1 }\n",
	)
	.expect("write input");

	let Manager = Manager(&Root);

	let Kind = SidePassCache::Kind::LifecyclePhase;

	let Input = Kind.Input_Digest(&Root);

	let Rows0 = vec![Lifecycle_Row("Starting", 1)];

	Store::Upstream::LifecyclePhase::Write(&Store, &Rows0).expect("write rows");

	Store::Shard::Seal::All::Fn(&Store).expect("seal baseline");

	let Digest0 =
		Store::Foundation::Family::Table_Digest::Fn(&Store, "LifecyclePhase")
			.expect("table digest");

	let Shards0: Vec<String> = Store::Shard::All::Fn()
		.into_iter()
		.map(|Each| {
			Store::Shard::Digest::Fn(&Store, Each).expect("shard digest")
		})
		.collect();

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));
	}

	let Rows1 = vec![Lifecycle_Row("Starting", 1), Lifecycle_Row("Ready", 2)];

	let Shard = Shard::Upstream;

	let Shards = [Shard];

	let mut Passes = vec![
		SidePass::Pass::New("lifecyclePhase", || {
			Store::Shard::Publish::Fn(&Store, Shard, || {
				Store::Upstream::LifecyclePhase::Write(&Store, &Rows1)
			})
		}),

		SidePass::Pass::New("failing", || {
			Err::<usize, String>(String::from("injected failure"))
		}),
	];

	let Outcome = SidePass::Publish(&Store, &Shards, &mut Passes);

	assert!(!Outcome.Committed);

	assert!(
		Outcome
			.Results
			.iter()
			.any(|(Name, Result)| { *Name == "failing" && Result.is_err() })
	);

	assert_eq!(
		Store::Upstream::LifecyclePhase::Read(&Store).expect("read rows"),

		Rows0
	);

	assert_eq!(
		Store::Foundation::Family::Table_Digest::Fn(&Store, "LifecyclePhase")
			.expect("table digest"),

		Digest0
	);

	let Shards1: Vec<String> = Store::Shard::All::Fn()
		.into_iter()
		.map(|Each| {
			Store::Shard::Digest::Fn(&Store, Each).expect("shard digest")
		})
		.collect();

	assert_eq!(Shards1, Shards0);

	assert!(Store::Shard::Verify::Fn(&Store).expect("verify").is_empty());

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit(),

			"failed batch leaves the prior marker valid"
		);
	}

	// A changed input still reports Input_Changed after the failed batch: no
	// stale marker was pruned or re-recorded by the rolled-back publish.
	std::fs::write(
		&Input_File,

		b"export enum LifecyclePhase { Starting = 1, Ready = 2 }\n",
	)
	.expect("change input");

	let Changed_Input = Kind.Input_Digest(&Root);

	assert_ne!(Changed_Input, Input);

	{
		let Snap = Snapshot_Of(&Store);

		let Miss = SidePassCache::Probe(
			&Manager,

			&Root,

			Kind,

			&Changed_Input,

			Some(&Snap),
		);

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Input_Changed);
	}

	std::fs::write(
		&Input_File,

		b"export enum LifecyclePhase { Starting = 1 }\n",
	)
	.expect("restore input");

	assert_eq!(Kind.Input_Digest(&Root), Input);

	let mut Passes = vec![SidePass::Pass::New("lifecyclePhase", || {
		Store::Shard::Publish::Fn(&Store, Shard, || {
			Store::Upstream::LifecyclePhase::Write(&Store, &Rows1)
		})
	})];

	let Outcome = SidePass::Publish(&Store, &Shards, &mut Passes);

	assert!(Outcome.Committed, "batch commits: {:?}", Outcome.Error);

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Why(),

			Why_Rebuilt::Output_Changed
		);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	assert!(Store::Shard::Verify::Fn(&Store).expect("verify").is_empty());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SidePass_Cache_Metrics_Summary_And_Hosted_Cache_Counters() {

	let Summary = SidePassCache::Summary {
		Hits: 3,

		Misses: 2,

		Derived: 4,

		Published: 1,

		Pruned: 5,
	};

	assert_eq!(
		Summary.Line(),

		"hits=3 misses=2 derived=4 published=1 pruned=5"
	);

	let Counters = SidePassCache::Counters::default();

	assert_eq!(Counters.Snapshot(), None);

	Counters.Record(&Summary);

	assert_eq!(Counters.Snapshot(), Some(Summary));

	Counters.Clear();

	assert_eq!(Counters.Snapshot(), None);

	let Root = TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "metrics");

	let Store = Root.join("Knowledge.redb");

	let Input_File = Lifecycle_Input(&Root);

	std::fs::create_dir_all(Input_File.parent().expect("input parent"))
		.expect("create input directory");

	std::fs::write(
		&Input_File,

		b"export enum LifecyclePhase { Starting = 1 }\n",
	)
	.expect("write input");

	let Manager = Prune_Manager(&Root);

	let Kind = SidePassCache::Kind::LifecyclePhase;

	let Input = Kind.Input_Digest(&Root);

	Store::Upstream::LifecyclePhase::Write(
		&Store,

		&[Lifecycle_Row("Starting", 1)],
	)
	.expect("write rows");

	let Before = Hosted::Cache::Metrics::Shared().Snapshot();

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			!SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));
	}

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	let Removed = Hosted::Cache::Key::Key::Of(
		SidePassCache::Namespace,

		"removedKind",

		"producer",

		"source",
	)
	.expect("removed key");

	Manager
		.Write(&Removed, &serde_json::json!({"bogus":true}))
		.expect("write removed kind entry");

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, Input.clone()),

			Some(&Snap),
		)
	};

	assert!(Report.Pruned >= 1);

	let After = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After.Hits >= Before.Hits + 1);

	assert!(After.Misses >= Before.Misses + 1);

	assert!(After.Writes >= Before.Writes + 1);

	assert!(After.Pruned >= Before.Pruned + Report.Pruned);

	// A corrupt marker read is observed by the shared Stage::Cache producer.
	Manager
		.Write(&Cache_Key(Kind, &Input), &serde_json::json!({"corrupt":true}))
		.expect("write corrupt marker for metrics");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			!SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	let Corrupt_After = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(
		Corrupt_After.Corrupt >= Before.Corrupt + 1,

		"corrupt marker read recorded by Hosted::Stage::Cache metrics"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SidePass_Cache_Record_Stage_Hit_Emits_Zero_Summary() {

	let Holder = SidePassCache::Shared();

	Holder.Clear();

	Holder.Record(&SidePassCache::Summary {
		Hits: 2,
		Misses: 1,
		Derived: 1,
		Published: 1,
		Pruned: 3,
	});

	let Empty = SidePassCache::Record_Stage_Hit();

	assert_eq!(Empty, SidePassCache::Summary::default());

	assert_eq!(Empty.Line(), "hits=0 misses=0 derived=0 published=0 pruned=0");

	assert_eq!(Holder.Snapshot(), Some(SidePassCache::Summary::default()));

	Holder.Clear();

	assert_eq!(Holder.Snapshot(), None);
}

#[test]
fn SidePass_Cache_Prune_Evicts_Stale_Generator_And_Configuration_Markers() {

	let Root =
		TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "owner-schema");

	let Store = Root.join("Knowledge.redb");

	let Input_File = Lifecycle_Input(&Root);

	std::fs::create_dir_all(Input_File.parent().expect("input parent"))
		.expect("create input directory");

	std::fs::write(
		&Input_File,

		b"export enum LifecyclePhase { Starting = 1 }\n",
	)
	.expect("write input");

	let Manager = Prune_Manager(&Root);

	let Kind = SidePassCache::Kind::LifecyclePhase;

	let Input = Kind.Input_Digest(&Root);

	Store::Upstream::LifecyclePhase::Write(
		&Store,

		&[Lifecycle_Row("Starting", 1)],
	)
	.expect("write rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));
	}

	let Outputs = {
		let Snap = Snapshot_Of(&Store);

		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(Decision.Is_Hit());

		Decision.Outputs().to_vec()
	};

	let Stale_Generator = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Rest.Fact.SidePass"),

		Generator: String::from(
			"Rest.Fact.SidePass.lifecyclePhase@0:land.fact-side-pass-cache/1",
		),

		Input_Digest: Input.clone(),

		Configuration_Digest: Kind.Configuration_Digest(),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Outputs),

		Outputs: Outputs.clone(),
	};

	let Stale_Generator_Key = Hosted::Stage::Cache::Identity::New(
		SidePassCache::Namespace,

		Kind.Name(),

		"Rest.Fact.SidePass.lifecyclePhase@0:land.fact-side-pass-cache/1",
	)
	.With_Input(&Input)
	.With_Configuration(&Kind.Configuration_Digest())
	.Key()
	.expect("stale generator key");

	Manager
		.Write(&Stale_Generator_Key, &Stale_Generator)
		.expect("write stale generator marker");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Generator_Changed);
	}

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, Input.clone()),

			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "stale generator marker is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Why(),

			Why_Rebuilt::Cold
		);
	}

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));
	}

	let Stale_Configuration = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Rest.Fact.SidePass"),

		Generator: Kind.Generator(),

		Input_Digest: Input.clone(),

		Configuration_Digest: String::from("old-configuration"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Outputs),

		Outputs: Outputs.clone(),
	};

	let Stale_Configuration_Key = Hosted::Stage::Cache::Identity::New(
		SidePassCache::Namespace,

		Kind.Name(),

		&Kind.Generator(),
	)
	.With_Input(&Input)
	.With_Configuration("old-configuration")
	.Key()
	.expect("stale configuration key");

	Manager
		.Write(&Stale_Configuration_Key, &Stale_Configuration)
		.expect("write stale configuration marker");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Configuration_Changed);
	}

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, Input.clone()),

			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "stale configuration marker is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Why(),

			Why_Rebuilt::Cold
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SidePass_Cache_Prune_Sweeps_Orphan_Objects_And_Keeps_Foreign_Namespaces() {

	let Root =
		TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "orphan-foreign");

	let Store = Root.join("Knowledge.redb");

	let Extension =
		Root.join("Dependency/Microsoft/Dependency/Editor/extensions/ext.a");

	std::fs::create_dir_all(&Extension).expect("create extension directory");

	std::fs::write(
		Extension.join("package.json"),

		b"{\"name\":\"ext\",\"publisher\":\"pub\",\"version\":\"1.0.0\"}"
	)
	.expect("write manifest");

	let Manager_Fn = Manager;

	let Manager = Prune_Manager(&Root);

	let Kind = SidePassCache::Kind::ExtensionCatalog;

	let Input = Kind.Input_Digest(&Root);

	Store::Interface::Extension::Write(&Store, &[Extension_Row()])
		.expect("write extension");

	let Surfaces_A: Vec<Store::Inventory::Surface::Type> = Vec::new();

	let Surfaces_B = vec![Surface_Row()];

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			Some(&Surfaces_A),
		));
	}

	let Object_A = {
		let Snap = Snapshot_Of(&Store);

		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(Decision.Is_Hit());

		Manager.Root().join("objects").join(
			Decision
				.Outputs()
				.iter()
				.find(|Each| Each.At == SidePassCache::Catalog_Surfaces_At)
				.expect("surfaces row")
				.Digest
				.clone(),
		)
	};

	assert!(Object_A.is_file());

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			Some(&Surfaces_B),
		));
	}

	let Object_B = {
		let Snap = Snapshot_Of(&Store);

		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(Decision.Is_Hit());

		assert_eq!(
			SidePassCache::Cached_Surfaces(&Manager, Decision.Outputs()),

			Some(Surfaces_B.clone())
		);

		Manager.Root().join("objects").join(
			Decision
				.Outputs()
				.iter()
				.find(|Each| Each.At == SidePassCache::Catalog_Surfaces_At)
				.expect("surfaces row")
				.Digest
				.clone(),
		)
	};

	assert!(Object_B.is_file());

	assert_ne!(Object_A, Object_B);

	assert!(
		!Object_A.is_file(),

		"re-record sweeps the replaced surfaces object"
	);

	let Orphan_Bytes = b"orphan-object".to_vec();

	let Orphan_Digest = Hosted::Digest::Bytes::Fn(&Orphan_Bytes);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Manager,

		&Orphan_Digest,

		&Orphan_Bytes
	));

	let Orphan = Manager.Root().join("objects").join(&Orphan_Digest);

	assert!(Orphan.is_file());

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(&Manager, &Root, &All_Inputs(&Root), Some(&Snap))
	};

	assert!(Report.Objects_Removed >= 1, "orphan object swept: {Report:?}");

	assert!(!Orphan.is_file());

	// A default manager keeps fresh unreferenced objects within Temp_Grace.
	let Grace_Bytes = b"grace-object".to_vec();

	let Grace_Digest = Hosted::Digest::Bytes::Fn(&Grace_Bytes);

	let Grace_Manager = Manager_Fn(&Root);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Grace_Manager,

		&Grace_Digest,

		&Grace_Bytes
	));

	let Grace_Object = Grace_Manager.Root().join("objects").join(&Grace_Digest);

	assert!(Grace_Object.is_file());

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Grace_Manager,

			&Root,

			&All_Inputs(&Root),

			Some(&Snap),
		)
	};

	assert_eq!(
		Report.Objects_Removed, 0,

		"fresh orphan stays within Temp_Grace"
	);

	assert!(Grace_Object.is_file());

	std::fs::remove_file(&Grace_Object).expect("remove grace object");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	let Foreign_Bytes = b"foreign-object".to_vec();

	let Foreign_Digest = Hosted::Digest::Bytes::Fn(&Foreign_Bytes);

	assert!(Hosted::Stage::Cache::Store_Object(
		&Manager,

		&Foreign_Digest,

		&Foreign_Bytes
	));

	let Foreign_Object = Manager.Root().join("objects").join(&Foreign_Digest);

	assert!(Foreign_Object.is_file());

	let Foreign_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("Target/Knowledge.redb#Other.Section"),

		Digest: Foreign_Digest.clone(),
	}];

	let Foreign_Marker = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Other.Stage"),

		Generator: String::from("Other@1"),

		Input_Digest: String::from("input"),

		Configuration_Digest: String::from("config"),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Foreign_Outputs),

		Outputs: Foreign_Outputs,
	};

	let Foreign_Key = Hosted::Cache::Key::Key::Of(
		"other-stage",

		"other-marker",

		"producer",

		"source",
	)
	.expect("foreign key");

	Manager.Write(&Foreign_Key, &Foreign_Marker).expect("write foreign marker");

	let Colliding_Key = Hosted::Cache::Key::Key::Of(
		"other-stage",

		Kind.Name(),

		"producer",

		"source",
	)
	.expect("colliding key");

	Manager
		.Write(&Colliding_Key, &serde_json::json!({"foreign":true}))
		.expect("write colliding foreign entry");

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(&Manager, &Root, &All_Inputs(&Root), Some(&Snap))
	};

	assert_eq!(Report.Dead, 0, "valid side-pass marker is kept");

	assert!(
		Foreign_Object.is_file(),

		"foreign marker's object is referenced and kept"
	);

	assert!(Manager.Entries().iter().any(|Entry| {
		Entry.Namespace == "other-stage" && Entry.Name == "other-marker"
	}));

	assert!(Manager.Entries().iter().any(|Entry| {
		Entry.Namespace == "other-stage" && Entry.Name == Kind.Name()
	}));

	let Report = SidePassCache::Invalidate_Kind(&Manager, Kind);

	assert!(Report.Dead >= 1);

	assert!(
		!Object_B.is_file(),

		"kind invalidation sweeps the side-pass surfaces object"
	);

	assert!(
		Foreign_Object.is_file(),

		"foreign marker's object survives kind invalidation"
	);

	let Report = SidePassCache::Invalidate(&Manager);

	assert_eq!(Report.Dead, 0, "no side-pass markers remain: {Report:?}");

	assert!(
		Foreign_Object.is_file(),

		"foreign marker's object survives full side-pass invalidation"
	);

	assert!(Manager.Entries().iter().any(|Entry| {
		Entry.Namespace == "other-stage" && Entry.Name == "other-marker"
	}));

	assert!(Manager.Entries().iter().any(|Entry| {
		Entry.Namespace == "other-stage" && Entry.Name == Kind.Name()
	}));

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SidePass_Cache_Unaffected_By_Sharded_FactCache_Migration_And_Compaction() {

	let Root = TestSupport::Scratch::Dir::Fn(
		"rest-sidepass-cache",

		"fact-cache-shards",
	);

	let Store = Root.join("Knowledge.redb");

	let Input_File = Lifecycle_Input(&Root);

	std::fs::create_dir_all(Input_File.parent().expect("input parent"))
		.expect("create input directory");

	std::fs::write(
		&Input_File,

		b"export enum LifecyclePhase { Starting = 1 }\n",
	)
	.expect("write input");

	let Manager = Prune_Manager(&Root);

	let Kind = SidePassCache::Kind::LifecyclePhase;

	let Input = Kind.Input_Digest(&Root);

	Store::Upstream::LifecyclePhase::Write(
		&Store,

		&[Lifecycle_Row("Starting", 1)],
	)
	.expect("write rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));
	}

	let Entries_Before = Manager.Entries().len();

	let Metrics_Before = Hosted::Cache::Metrics::Shared().Snapshot();

	let Config = Hosted::FactScan::Configuration::FactScanConfigurationRow {
		Enabled: true,

		Directory: Root.join("fact-cache"),

		Max_Bytes: Hosted::FactScan::Configuration::Default_Max_Bytes,

		Batch_Records: Hosted::FactScan::Configuration::Default_Batch_Records,

		Batch_Bytes: Hosted::FactScan::Configuration::Default_Batch_Bytes,

		Version: String::from("rest-sidepass-factcache-test/1"),

		Threads: 1,
	};

	let Envelope = Store::Cache::FactScan::Record::Envelope {
		Schema: Hosted::FactScan::Schema.to_string(),

		Key: String::from("legacy-key"),

		Version: Config.Version.clone(),

		Relative: String::from("src/vs/base/common/a.ts"),

		Content_SHA256: String::from("content-sha"),

		Kinds_SHA256: String::new(),

		Enums_SHA256: String::new(),

		Payload: b"payload".to_vec(),
	};

	{
		let Legacy = Store::Cache::FactScan::Session::Open(&Config)
			.expect("open legacy cache");

		assert!(Legacy.Write(&Envelope).expect("write legacy record"));

		assert_eq!(Legacy.Flush().expect("flush legacy record"), 1);
	}

	assert!(Store::Cache::FactScan::Path::Fn(&Config).is_file());

	let Migrated = LibraryRest::Fact::Scan::Cache::Migration::Migrate(&Config)
		.expect("migrate fact cache");

	assert!(Migrated.Migrated >= 1);

	assert!(!Store::Cache::FactScan::Path::Fn(&Config).is_file());

	assert!(Store::Cache::FactScan::Shard::Present::Fn(&Config));

	let Clock = Hosted::Time::Manual_Clock::New(1_700_000_000_000);

	let _ = LibraryRest::Fact::Scan::Cache::Store::Prune::Fn(&Config, &Clock)
		.expect("prune fact cache");

	let _ = LibraryRest::Fact::Scan::Cache::Store::Compact::One(
		&Config,

		Store::Cache::FactScan::Shard::FactScanShard::Base,
	)
	.expect("compact fact cache");

	let Metrics_After = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(
		Metrics_After.Migration_Migrated
			>= Metrics_Before.Migration_Migrated + 1,

		"sharded fact-cache migration is recorded in the shared cache metrics"
	);

	assert!(
		Hosted::Cache::Metrics::Shards()
			.iter()
			.any(|Row| Row.Label == "fact-cache/Base"),

		"per-shard fact-cache metrics are recorded under the Base shard label"
	);

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit(),

			"fact-cache migration/prune/compact leave the side-pass hit intact"
		);
	}

	assert_eq!(Manager.Entries().len(), Entries_Before);

	{
		let Snap = Snapshot_Of(&Store);

		let Report = SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, Input.clone()),

			Some(&Snap),
		);

		assert_eq!(Report.Dead, 0);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SidePass_Cache_Store_Shard_Migration_Seal_And_Schema_Audit() {

	let Root =
		TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "shard-seal");

	let Store = Root.join("Knowledge.redb");

	let Input_File = Lifecycle_Input(&Root);

	std::fs::create_dir_all(Input_File.parent().expect("input parent"))
		.expect("create input directory");

	std::fs::write(
		&Input_File,

		b"export enum LifecyclePhase { Starting = 1 }\n",
	)
	.expect("write input");

	let Manager = Prune_Manager(&Root);

	let Kind = SidePassCache::Kind::LifecyclePhase;

	let Input = Kind.Input_Digest(&Root);

	Store::Upstream::LifecyclePhase::Write(
		&Store,

		&[Lifecycle_Row("Starting", 1)],
	)
	.expect("write rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));
	}

	assert!(
		!Store::Shard::Verify::Fn(&Store).expect("verify unsealed").is_empty()
	);

	assert!(Store::Shard::Migrate::Fn(&Store).expect("adopt manifests") > 0);

	assert!(
		Store::Shard::Verify::Fn(&Store).expect("verify adopted").is_empty()
	);

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit(),

			"shard migration preserves the side-pass hit"
		);
	}

	assert_eq!(Store::Shard::Migrate::Fn(&Store).expect("migrate again"), 0);

	assert_eq!(Store::Shard::Seal::All::Fn(&Store).expect("seal all"), 0);

	Store::Foundation::Family::Write_Metadata::Fn(
		&Store,

		"Metadata/shard/Upstream",

		&serde_json::json!({
			"Digest":"tampered",
			"Families":0,
			"Schema":Store::Shard::Seal::Schema,
			"Scope":"global",
			"Shard":"Upstream",
		}),
	)
	.expect("tamper shard manifest");

	assert!(
		!Store::Shard::Verify::Fn(&Store).expect("verify tampered").is_empty()
	);

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit(),

			"shard manifest drift is not a side-pass output change"
		);
	}

	assert!(Store::Shard::Seal::All::Fn(&Store).expect("reseal") > 0);

	assert!(
		Store::Shard::Verify::Fn(&Store).expect("verify resealed").is_empty()
	);

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SidePass_Cache_Rejects_Foreign_Stage_And_Current_Key_Stale_Payload() {

	let Root =
		TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "foreign-stage");

	let Store = Root.join("Knowledge.redb");

	let Input_File = Lifecycle_Input(&Root);

	std::fs::create_dir_all(Input_File.parent().expect("input parent"))
		.expect("create input directory");

	std::fs::write(
		&Input_File,

		b"export enum LifecyclePhase { Starting = 1 }\n",
	)
	.expect("write input");

	let Manager = Prune_Manager(&Root);

	let Kind = SidePassCache::Kind::LifecyclePhase;

	let Input = Kind.Input_Digest(&Root);

	Store::Upstream::LifecyclePhase::Write(
		&Store,

		&[Lifecycle_Row("Starting", 1)],
	)
	.expect("write rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));
	}

	let Outputs = {
		let Snap = Snapshot_Of(&Store);

		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(Decision.Is_Hit());

		Decision.Outputs().to_vec()
	};

	let Key = Cache_Key(Kind, &Input);

	let Wrong_Stage = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: String::from("Other.Stage"),

		Generator: Kind.Generator(),

		Input_Digest: Input.clone(),

		Configuration_Digest: Kind.Configuration_Digest(),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Outputs),

		Outputs: Outputs.clone(),
	};

	Manager.Write(&Key, &Wrong_Stage).expect("write foreign stage marker");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Unknown);
	}

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, Input.clone()),

			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "foreign stage marker is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Why(),

			Why_Rebuilt::Cold
		);
	}

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));
	}

	let Stale_Current_Key = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: SidePassCache::Stage.to_string(),

		Generator: String::from(
			"Rest.Fact.SidePass.lifecyclePhase@0:land.fact-side-pass-cache/1",
		),

		Input_Digest: Input.clone(),

		Configuration_Digest: Kind.Configuration_Digest(),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Outputs),

		Outputs: Outputs.clone(),
	};

	Manager
		.Write(&Key, &Stale_Current_Key)
		.expect("write current-key stale marker");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Unknown);
	}

	let Report = SidePassCache::Prune(
		&Manager,

		&Root,

		&Inputs_With(&Root, Kind, Input.clone()),

		None,
	);

	assert!(
		Report.Dead >= 1,

		"stale current-key marker is dead without snapshot: {Report:?}"
	);

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Why(),

			Why_Rebuilt::Cold
		);
	}

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SidePass_Cache_Prune_Validates_Marker_Outputs_And_Envelope_Identity() {

	let Root =
		TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "output-envelope");

	let Store = Root.join("Knowledge.redb");

	let Input_File = Lifecycle_Input(&Root);

	std::fs::create_dir_all(Input_File.parent().expect("input parent"))
		.expect("create input directory");

	std::fs::write(
		&Input_File,

		b"export enum LifecyclePhase { Starting = 1 }\n",
	)
	.expect("write input");

	let Manager = Prune_Manager(&Root);

	let Kind = SidePassCache::Kind::LifecyclePhase;

	let Input = Kind.Input_Digest(&Root);

	Store::Upstream::LifecyclePhase::Write(
		&Store,

		&[Lifecycle_Row("Starting", 1)],
	)
	.expect("write rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));
	}

	let Outputs = {
		let Snap = Snapshot_Of(&Store);

		let Decision =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(Decision.Is_Hit());

		Decision.Outputs().to_vec()
	};

	let Key = Cache_Key(Kind, &Input);

	let Empty_Outputs = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: SidePassCache::Stage.to_string(),

		Generator: Kind.Generator(),

		Input_Digest: Input.clone(),

		Configuration_Digest: Kind.Configuration_Digest(),

		Output_Digest: String::new(),

		Outputs: Vec::new(),
	};

	Manager.Write(&Key, &Empty_Outputs).expect("write empty outputs marker");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Output_Missing);
	}

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, Input.clone()),

			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "empty outputs marker is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Why(),

			Why_Rebuilt::Cold
		);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));
	}

	let Wrong_Output = vec![Hosted::Stage::Cache::Output {
		At: String::from("fact:Rest.Fact.SidePass.other#Output"),

		Digest: Outputs[0].Digest.clone(),
	}];

	let Wrong_Selector = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: SidePassCache::Stage.to_string(),

		Generator: Kind.Generator(),

		Input_Digest: Input.clone(),

		Configuration_Digest: Kind.Configuration_Digest(),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Wrong_Output),

		Outputs: Wrong_Output,
	};

	Manager.Write(&Key, &Wrong_Selector).expect("write wrong selector marker");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Output_Missing);
	}

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, Input.clone()),

			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "wrong selector marker is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Why(),

			Why_Rebuilt::Cold
		);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));
	}

	let Wrong_Digest = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: SidePassCache::Stage.to_string(),

		Generator: Kind.Generator(),

		Input_Digest: Input.clone(),

		Configuration_Digest: Kind.Configuration_Digest(),

		Output_Digest: String::from("wrong-output-digest"),

		Outputs: Outputs.clone(),
	};

	Manager.Write(&Key, &Wrong_Digest).expect("write wrong digest marker");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Unknown);
	}

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, Input.clone()),

			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "wrong output digest marker is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Why(),

			Why_Rebuilt::Cold
		);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));
	}

	let Stale_Envelope_Key = Hosted::Stage::Cache::Identity::New(
		SidePassCache::Namespace,

		Kind.Name(),

		"Rest.Fact.SidePass.lifecyclePhase@0:land.fact-side-pass-cache/1",
	)
	.With_Input(&Input)
	.With_Configuration(&Kind.Configuration_Digest())
	.Key()
	.expect("stale envelope key");

	let Current_Payload = Hosted::Stage::Cache::Marker {
		Schema: Hosted::Stage::Cache::Schema.to_string(),

		Stage: SidePassCache::Stage.to_string(),

		Generator: Kind.Generator(),

		Input_Digest: Input.clone(),

		Configuration_Digest: Kind.Configuration_Digest(),

		Output_Digest: Hosted::Stage::Cache::Digest_Outputs(&Outputs),

		Outputs: Outputs.clone(),
	};

	Manager
		.Write(&Stale_Envelope_Key, &Current_Payload)
		.expect("write stale envelope key marker");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Unknown);
	}

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, Input.clone()),

			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "stale envelope key marker is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Why(),

			Why_Rebuilt::Cold
		);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SidePass_Cache_Prune_Partial_Inputs_Keep_Unlisted_Kinds() {

	let Root =
		TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "partial-inputs");

	let Store = Root.join("Knowledge.redb");

	let Input_File = Lifecycle_Input(&Root);

	std::fs::create_dir_all(Input_File.parent().expect("input parent"))
		.expect("create input directory");

	std::fs::write(
		&Input_File,

		b"export enum LifecyclePhase { Starting = 1 }\n",
	)
	.expect("write input");

	let Manager = Prune_Manager(&Root);

	let Kind = SidePassCache::Kind::LifecyclePhase;

	let Input = Kind.Input_Digest(&Root);

	Store::Upstream::LifecyclePhase::Write(
		&Store,

		&[Lifecycle_Row("Starting", 1)],
	)
	.expect("write rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input,

			Some(&Snap),

			None
		));
	}

	let Removed = Hosted::Cache::Key::Key::Of(
		SidePassCache::Namespace,

		"removedKind",

		"producer",

		"source",
	)
	.expect("removed key");

	Manager
		.Write(&Removed, &serde_json::json!({"bogus":true}))
		.expect("write removed kind entry");

	// Empty inputs still prune the removed kind but keep the valid marker.
	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(&Manager, &Root, &[], Some(&Snap))
	};

	assert_eq!(Report.Dead, 1, "only the removed kind is dead: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	// A partial input set for another kind keeps the unlisted valid marker.
	let Partial =
		[(SidePassCache::Kind::RouteShell, String::from("route-input"))];

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(&Manager, &Root, &Partial, Some(&Snap))
	};

	assert_eq!(Report.Dead, 0, "unlisted valid kind is kept: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	// Supplying a stale current input evicts the marker as before.
	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, String::from("stale-input")),

			Some(&Snap),
		)
	};

	assert!(Report.Dead >= 1, "stale supplied input evicts marker: {Report:?}");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			!SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SidePass_Cache_Prune_Respects_Active_Lease_And_Evicts_After_Release() {

	let Root = TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "lease");

	let Store = Root.join("Knowledge.redb");

	let Input_File = Lifecycle_Input(&Root);

	std::fs::create_dir_all(Input_File.parent().expect("input parent"))
		.expect("create input directory");

	std::fs::write(
		&Input_File,

		b"export enum LifecyclePhase { Starting = 1 }\n",
	)
	.expect("write input");

	let Manager = Prune_Manager(&Root);

	let Kind = SidePassCache::Kind::LifecyclePhase;

	let Input0 = Kind.Input_Digest(&Root);

	Store::Upstream::LifecyclePhase::Write(
		&Store,

		&[Lifecycle_Row("Starting", 1)],
	)
	.expect("write rows");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input0,

			Some(&Snap),

			None
		));
	}

	std::fs::write(
		&Input_File,

		b"export enum LifecyclePhase { Starting = 1, Ready = 2 }\n",
	)
	.expect("change input");

	let Input1 = Kind.Input_Digest(&Root);

	assert_ne!(Input1, Input0);

	let Lease = Manager
		.Lease(&Cache_Key(Kind, &Input0))
		.expect("acquire marker slot lease");

	// The stale-input marker is dead but leased, so prune cannot evict it.
	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, Input1.clone()),

			Some(&Snap),
		)
	};

	assert_eq!(
		Report.Dead, 0,

		"leased stale marker is not evicted: {Report:?}"
	);

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Input_Changed);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input0, Some(&Snap))
				.Is_Hit()
		);
	}

	drop(Lease);

	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,

			&Root,

			&Inputs_With(&Root, Kind, Input1.clone()),

			Some(&Snap),
		)
	};

	assert!(
		Report.Dead >= 1,

		"stale marker evicted after lease release: {Report:?}"
	);

	{
		let Snap = Snapshot_Of(&Store);

		assert_eq!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap))
				.Why(),

			Why_Rebuilt::Cold
		);

		assert!(SidePassCache::Record(
			&Manager,

			&Root,

			Kind,

			&Input1,

			Some(&Snap),

			None
		));

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input1, Some(&Snap))
				.Is_Hit()
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::{Path, PathBuf};

use Hosted::Stage::Why_Rebuilt;

use LibraryRest::CLI::Run::Inspect::Fact::{SidePass, SidePassCache};

use Store::{
	Foundation::Family::Snapshot::FamilySnapshotType as Snapshot,
	Shard::Enum::StoreShardEnum as Shard,
};
