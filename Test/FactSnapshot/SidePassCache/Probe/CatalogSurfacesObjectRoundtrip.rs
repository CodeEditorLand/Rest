//! # Test::FactSnapshot::SidePassCache::Probe::CatalogSurfacesObjectRoundtrip: catalog contribution surfaces content-addressed object roundtrip
//!
//! ## Contract
//!
//! - `Fn`: ExtensionCatalog records its contribution surfaces as a
//!   content-addressed section object; a hit decodes the same surfaces, and
//!   deleting the object turns the next probe into `Output_Missing` until
//!   re-recorded.

/// Catalog surfaces roundtrip as a content-addressed object and miss when the object is deleted.
#[test]
pub fn Fn() {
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

use Hosted::Stage::Why_Rebuilt;
use LibraryRest::CLI::Run::Inspect::Fact::SidePassCache;

use crate::SidePassCache::Support::{
	Cache::Manager::Fn as Manager,
	Cache::SnapshotOf::Fn as Snapshot_Of,
};
