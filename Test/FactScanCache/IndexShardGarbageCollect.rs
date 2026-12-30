//! # Test::FactScanCache::IndexShardGarbageCollect: per-source-group GC
//! reference partitioning and per-shard database GC equivalence
//!
//! ## Contract
//!
//! - `Reference::Grouped` partitions live keys by the Store shard owner's
//!   `Shard::Of::Relative` classifier: each group has its own manifest key plus
//!   only its files' index, contribution and needed symbol keys, and the union
//!   of the group keys equals the single-reference key set.
//! - Running the sharded Store GC leaf per source-group shard database removes
//!   only each shard's unreferenced current-generation record, retains all live
//!   records, and the union of the per-shard surviving key sets equals the
//!   surviving key set of one combined database after standalone GC.
//! - A corrupt manifest in one shard skips standalone GC for that shard (its
//!   orphan stays and live records stay) while another shard's GC still removes
//!   its orphan (corrupt-shard isolation).
//!
//! ## Limits
//!
//! - Uses the typed `Store::Cache::FactScan::Shard` layout/classifier and
//!   `Shard::Garbage_Collect::Fn`; Rest's sharded-session wiring is owned by
//!   task-452 and not duplicated here.

use std::collections::BTreeSet;

use LibraryRest::Fact::Scan::{Cache, Partial};

use super::Support::Scratch;

const KINDS:&str = "kinds-gc";

const ENUMS:&str = "enums-gc";

fn Stamp() -> Hosted::Derivation::Incremental::Stamp {
	Hosted::Derivation::Incremental::Stamp {
		Size:1,

		Modified:1,

		Modified_Nanos:0,

		Change:1,

		Change_Nanos:0,

		Created:0,

		Created_Nanos:0,

		File_ID:1,

		Volume:1,

		Attributes:0,

		Is_File:true,

		Trusted:true,
	}
}

fn Write_File(
	Config:&Hosted::FactScan::Configuration::Struct,

	Relative:&str,

	Content:&str,

	Needs_Symbols:bool,

	Paths:Vec<String>,
) {
	let Session =
		Store::Cache::FactScan::Session::Open(Config).expect("open shard");

	let Manifest_Key = Cache::Key::Index_Manifest::Fn(&Config.Version);

	let Manifest = Cache::Record::Index_Manifest(
		&Manifest_Key,
		&Config.Version,
		Paths,
	);

	assert_eq!(Session.Write(&Manifest), Ok(true));

	let Index_Key = Cache::Key::Index::Fn(&Config.Version, Relative);

	let Entry = Cache::Index::Entry {
		Stamp:Stamp(),

		Needs_Symbols,

		Scanned:true,

		Skipped:false,
	};

	let Index = Cache::Record::Index(
		&Index_Key,
		&Config.Version,
		Relative,
		Content,
		Entry,
	);

	assert_eq!(Session.Write(&Index), Ok(true));

	let Contribution_Key = Cache::Key::Contribution::Fn(
		&Config.Version,
		Relative,
		Content,
		KINDS,
		ENUMS,
	);

	let mut Part = Partial::Struct::default();

	Part.Scanned = 1;

	let Contribution = Cache::Record::Contribution(
		&Contribution_Key,
		&Config.Version,
		Relative,
		Content,
		KINDS,
		ENUMS,
		Part,
	);

	assert_eq!(Session.Write(&Contribution), Ok(true));

	if Needs_Symbols {
		let Symbols_Key =
			Cache::Key::Symbols::Fn(&Config.Version, Relative, Content);

		let Symbols = Cache::Record::Symbols(
			&Symbols_Key,
			&Config.Version,
			Relative,
			Content,
			Vec::new(),
			Vec::new(),
		);

		assert_eq!(Session.Write(&Symbols), Ok(true));
	}

	let Orphan_Key = format!("orphan-{Relative}");

	let Orphan = Store::Cache::FactScan::Record::Envelope {
		Schema:Hosted::FactScan::Schema.to_string(),

		Key:Orphan_Key,

		Version:Config.Version.clone(),

		Relative:String::from("vs/product/orphan.ts"),

		Content_SHA256:String::from("orphan"),

		Kinds_SHA256:String::new(),

		Enums_SHA256:String::new(),

		Payload:b"orphan".to_vec(),
	};

	assert_eq!(Session.Write(&Orphan), Ok(true));

	assert_eq!(Session.Flush(), Ok(if Needs_Symbols { 5 } else { 4 }));
}

fn Keys(Config:&Hosted::FactScan::Configuration::Struct) -> BTreeSet<String> {
	Store::Cache::FactScan::Keys::Fn(Config)
		.expect("list keys")
		.into_iter()
		.collect()
}

#[test]
fn Per_Group_GC_Equivalence_And_Corrupt_Shard_Isolation() {
	let Scratch = Scratch::New("index-gc-groups");

	let Base = Scratch.Config(true);

	let Version = Base.Version.clone();

	let Files = vec![
		(
			String::from("vs/base/common/a.ts"),
			String::from("hash-a"),
			true,
		),
		(
			String::from("vs/editor/common/b.ts"),
			String::from("hash-b"),
			true,
		),
	];

	let Classified:Vec<(Store::Cache::FactScan::Shard::Enum, String, String, bool)> =
		Files
			.iter()
			.map(|(Relative, Content, Needs)| {
				(
					Store::Cache::FactScan::Shard::Of::Relative(Relative),
					Relative.clone(),
					Content.clone(),
					*Needs,
				)
			})
			.collect();

	let Groups = Cache::Garbage_Collect::Reference::Grouped(
		&Version,
		Classified,
		KINDS,
		ENUMS,
	);

	assert_eq!(Groups.len(), 2);

	let mut Union = Cache::Garbage_Collect::Reference::New(&Version);

	for (Relative, Content, Needs) in &Files {
		Union.Add_File(&Version, Relative, Content, *Needs, KINDS, ENUMS);
	}

	let mut Group_Union:BTreeSet<String> = BTreeSet::new();

	for (_, Each) in Groups.iter() {
		assert_eq!(Each.Keys().len(), 4);

		for Key in Each.Keys().iter() {
			Group_Union.insert(Key.clone());
		}
	}

	let Union_Keys:BTreeSet<String> = Union.Keys().iter().cloned().collect();

	assert_eq!(Group_Union, Union_Keys);

	let Base_Shard = Store::Cache::FactScan::Shard::Configuration::Fn(
		&Base,
		Store::Cache::FactScan::Shard::Enum::Base,
	);

	let Editor_Shard = Store::Cache::FactScan::Shard::Configuration::Fn(
		&Base,
		Store::Cache::FactScan::Shard::Enum::Editor,
	);

	Write_File(
		&Base_Shard,
		"vs/base/common/a.ts",
		"hash-a",
		true,
		vec![String::from("vs/base/common/a.ts")],
	);

	Write_File(
		&Editor_Shard,
		"vs/editor/common/b.ts",
		"hash-b",
		true,
		vec![String::from("vs/editor/common/b.ts")],
	);

	assert_eq!(Store::Cache::FactScan::Count::Fn(&Base_Shard), Ok(5));

	assert_eq!(Store::Cache::FactScan::Count::Fn(&Editor_Shard), Ok(5));

	let mut Keep_By_Shard:bbtree::unsync::BBTreeMap<
		Store::Cache::FactScan::Shard::Enum,
		bbtree::unsync::BBTreeSet<String>,
	> = bbtree::unsync::BBTreeMap::new();

	for (Shard, Each) in Groups.iter() {
		let mut Keys = bbtree::unsync::BBTreeSet::new();

		for Key in Each.Keys().iter() {
			Keys.insert(Key.clone());
		}

		Keep_By_Shard.insert(*Shard, Keys);
	}

	// The sharded Store GC leaf runs each shard's own live-key set and removes
	// only each shard's orphan.
	assert_eq!(
		Store::Cache::FactScan::Shard::Garbage_Collect::Fn(&Base, &Keep_By_Shard, 0),
		Ok(2)
	);

	assert_eq!(Store::Cache::FactScan::Count::Fn(&Base_Shard), Ok(4));

	assert_eq!(Store::Cache::FactScan::Count::Fn(&Editor_Shard), Ok(4));

	assert!(
		!Keys(&Base_Shard).contains(&String::from("orphan-vs/base/common/a.ts"))
	);

	assert!(
		!Keys(&Editor_Shard)
			.contains(&String::from("orphan-vs/editor/common/b.ts"))
	);

	{
		let Session = Store::Cache::FactScan::Session::Open(&Base_Shard)
			.expect("open base shard");

		assert!(
			Session
				.Read(&Cache::Key::Index::Fn(&Version, "vs/base/common/a.ts"))
				.is_some()
		);

		assert!(
			Session
				.Read(&Cache::Key::Contribution::Fn(
					&Version,
					"vs/base/common/a.ts",
					"hash-a",
					KINDS,
					ENUMS,
				))
				.is_some()
		);

		assert!(
			Session
				.Read(&Cache::Key::Symbols::Fn(
					&Version,
					"vs/base/common/a.ts",
					"hash-a",
				))
				.is_some()
		);
	}

	// Combined database: same live records plus both orphans; standalone GC
	// removes both and the surviving key set equals the union of shard survivors.
	let mut Combined = Base.clone();

	Combined.Directory = Scratch.Root.join("combined");

	{
		let Session =
			Store::Cache::FactScan::Session::Open(&Combined).expect("open combined");

		let Manifest_Key = Cache::Key::Index_Manifest::Fn(&Version);

		let Manifest = Cache::Record::Index_Manifest(
			&Manifest_Key,
			&Version,
			vec![
				String::from("vs/base/common/a.ts"),
				String::from("vs/editor/common/b.ts"),
			],
		);

		assert_eq!(Session.Write(&Manifest), Ok(true));

		for (Relative, Content) in [
			("vs/base/common/a.ts", "hash-a"),
			("vs/editor/common/b.ts", "hash-b"),
		] {
			let Index_Key = Cache::Key::Index::Fn(&Version, Relative);

			let Entry = Cache::Index::Entry {
				Stamp:Stamp(),

				Needs_Symbols:true,

				Scanned:true,

				Skipped:false,
			};

			let Index = Cache::Record::Index(
				&Index_Key,
				&Version,
				Relative,
				Content,
				Entry,
			);

			assert_eq!(Session.Write(&Index), Ok(true));

			let Contribution_Key = Cache::Key::Contribution::Fn(
				&Version, Relative, Content, KINDS, ENUMS,
			);

			let mut Part = Partial::Struct::default();

			Part.Scanned = 1;

			let Contribution = Cache::Record::Contribution(
				&Contribution_Key,
				&Version,
				Relative,
				Content,
				KINDS,
				ENUMS,
				Part,
			);

			assert_eq!(Session.Write(&Contribution), Ok(true));

			let Symbols_Key =
				Cache::Key::Symbols::Fn(&Version, Relative, Content);

			let Symbols = Cache::Record::Symbols(
				&Symbols_Key,
				&Version,
				Relative,
				Content,
				Vec::new(),
				Vec::new(),
			);

			assert_eq!(Session.Write(&Symbols), Ok(true));
		}

		for Orphan_Key in ["orphan-a", "orphan-b"] {
			let Orphan = Store::Cache::FactScan::Record::Envelope {
				Schema:Hosted::FactScan::Schema.to_string(),

				Key:String::from(Orphan_Key),

				Version:Version.clone(),

				Relative:String::from("vs/product/orphan.ts"),

				Content_SHA256:String::from("orphan"),

				Kinds_SHA256:String::new(),

				Enums_SHA256:String::new(),

				Payload:b"orphan".to_vec(),
			};

			assert_eq!(Session.Write(&Orphan), Ok(true));
		}

		assert_eq!(Session.Flush(), Ok(9));
	}

	assert_eq!(
		Cache::Garbage_Collect::Fn(&Combined, KINDS, ENUMS, 0),
		Ok(2)
	);

	let mut Shard_Union:BTreeSet<String> = Keys(&Base_Shard);

	Shard_Union.extend(Keys(&Editor_Shard));

	assert_eq!(Keys(&Combined), Shard_Union);

	assert_eq!(Keys(&Combined).len(), 7);

	// Corrupt manifest in one shard: standalone GC skips that shard (orphan
	// and live records stay) while another shard's GC still removes its orphan.
	let Platform_Shard = Store::Cache::FactScan::Shard::Configuration::Fn(
		&Base,
		Store::Cache::FactScan::Shard::Enum::Platform,
	);

	Write_File(
		&Platform_Shard,
		"vs/platform/common/c.ts",
		"hash-c",
		false,
		vec![String::from("vs/platform/common/c.ts")],
	);

	{
		let Session = Store::Cache::FactScan::Session::Open(&Platform_Shard)
			.expect("open platform shard");

		let Manifest_Key = Cache::Key::Index_Manifest::Fn(&Version);

		assert_eq!(
			Session.Write_Raw(&Manifest_Key, b"corrupt manifest"),
			Ok(true)
		);
	}

	assert_eq!(Store::Cache::FactScan::Count::Fn(&Platform_Shard), Ok(4));

	assert_eq!(
		Cache::Garbage_Collect::Fn(&Platform_Shard, KINDS, ENUMS, 0),
		Ok(0)
	);

	assert_eq!(Store::Cache::FactScan::Count::Fn(&Platform_Shard), Ok(4));

	let Workbench_Shard = Store::Cache::FactScan::Shard::Configuration::Fn(
		&Base,
		Store::Cache::FactScan::Shard::Enum::Workbench,
	);

	Write_File(
		&Workbench_Shard,
		"vs/workbench/common/d.ts",
		"hash-d",
		false,
		vec![String::from("vs/workbench/common/d.ts")],
	);

	assert_eq!(
		Cache::Garbage_Collect::Fn(&Workbench_Shard, KINDS, ENUMS, 0),
		Ok(1)
	);

	assert_eq!(Store::Cache::FactScan::Count::Fn(&Workbench_Shard), Ok(3));
}
