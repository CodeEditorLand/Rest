//! # Test::FactSnapshot::SidePassCache::Prune::SweepsOrphanObjectsAndKeepsForeignNamespaces: orphan object sweep and foreign namespace preservation
//!
//! ## Contract
//!
//! - `Fn`: re-recording different surfaces sweeps the replaced object, prune
//!   sweeps standalone orphan objects, and foreign namespace markers/objects
//!   and colliding foreign names survive prune, kind invalidation and full
//!   invalidation.

/// Orphan objects sweep while foreign namespaces and colliding foreign names survive.
#[test]
pub fn Fn() {
	let Root =
		TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "orphan-foreign");

	let Store = Root.join("Knowledge.redb");

	let Extension =
		Root.join("Dependency/Microsoft/Dependency/Editor/extensions/ext.a");

	std::fs::create_dir_all(&Extension).expect("create extension directory");

	std::fs::write(
		Extension.join("package.json"),
		b"{\"name\":\"ext\",\"publisher\":\"pub\",\"version\":\"1.0.0\"}",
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

use LibraryRest::CLI::Run::Inspect::Fact::SidePassCache;

use crate::SidePassCache::Support::{
	Cache::Manager::Fn as Manager,
	Cache::PruneManager::Fn as Prune_Manager,
	Cache::SnapshotOf::Fn as Snapshot_Of,
	Input::AllInputs::Fn as All_Inputs,
	Row::ExtensionRow::Fn as Extension_Row,
	Row::SurfaceRow::Fn as Surface_Row,
};
