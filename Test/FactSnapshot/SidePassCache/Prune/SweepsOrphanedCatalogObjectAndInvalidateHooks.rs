//! # Test::FactSnapshot::SidePassCache::Prune::SweepsOrphanedCatalogObjectAndInvalidateHooks: orphaned catalog object sweep and explicit invalidation hooks
//!
//! ## Contract
//!
//! - `Fn`: a corrupt cached surfaces object misses and `Record` heals it; a
//!   stale catalog marker evicts and its orphaned surfaces object is swept;
//!   `Invalidate_Kind` evicts only the named kind and `Invalidate` evicts all
//!   side-pass markers and sweeps unreferenced objects.

/// Prune sweeps orphaned catalog objects and explicit invalidation evicts by
/// kind or all.
#[test]
pub fn Fn() {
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

use Hosted::Stage::Why_Rebuilt;
use LibraryRest::CLI::Run::Inspect::Fact::SidePassCache;

use crate::SidePassCache::Support::{
	Cache::{
		CacheKey::Fn as Cache_Key,
		PruneManager::Fn as Prune_Manager,
		SnapshotOf::Fn as Snapshot_Of,
	},
	Input::{
		AllInputs::Fn as All_Inputs,
		LifecycleInput::Fn as Lifecycle_Input,
	},
	Row::{
		ExtensionRow::Fn as Extension_Row,
		LifecycleRow::Fn as Lifecycle_Row,
	},
};
