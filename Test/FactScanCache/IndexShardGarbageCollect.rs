//! # Test::FactScanCache::IndexShardGarbageCollect: per-source-group GC on the sharded cache
//!
//! ## Contract
//!
//! - `Reference::Grouped` partitions live keys by the Store shard owner's
//!   `Shard::Of::Relative` classifier: each group has its own manifest key plus
//!   only its files' index, contribution and needed symbol keys, and the union
//!   of the group keys equals the single-reference key set.
//! - On the sharded cache, per-shard `Shard::Garbage_Collect::Fn` with the
//!   grouped keep map removes each shard's unreferenced current-generation
//!   record, retains all live records, records per-shard compaction verdicts
//!   for the mutated shards only, and the surviving key set equals one
//!   single-cache database after standalone GC (sharded/single equivalence).
//! - With a corrupt manifest in the Other shard, `Collect_Grouped` still
//!   removes a shard's orphan using that shard's keep set (corrupt manifest is
//!   kept for `Cache::Migration::Verify`, which rebuilds it from valid shard
//!   indexes).
//!
//! ## Limits
//!
//! - Uses the typed `Store::Cache::FactScan::Shard` layout/classifier; Rest
//!   sharded-session wiring is owned by task-452.

use bbtree::unsync::BBTreeSet;

use LibraryRest::Fact::Scan::{Cache, Partial};

use super::Support::Scratch;

const KINDS: &str = "kinds-gc";

const ENUMS: &str = "enums-gc";

fn Stamp() -> Hosted::Derivation::Incremental::Stamp {

	Hosted::Derivation::Incremental::Stamp {
		Size: 1,

		Modified: 1,

		Modified_Nanos: 0,

		Change: 1,

		Change_Nanos: 0,

		Created: 0,

		Created_Nanos: 0,

		File_ID: 1,

		Volume: 1,

		Attributes: 0,

		Is_File: true,

		Trusted: true,
	}
}

fn Write_File(
	Session: &Store::Cache::FactScan::Shard::Session::ShardSessionRow,

	Version: &str,

	Relative: &str,

	Content: &str,

	Needs_Symbols: bool,
) {

	let Index_Key = Cache::Key::Index::Fn(Version, Relative);

	let Entry = Cache::Index::Entry {
		Stamp: Stamp(),

		Needs_Symbols,

		Scanned: true,

		Skipped: false,
	};

	let Index =
		Cache::Record::Index(&Index_Key, Version, Relative, Content, Entry);

	assert_eq!(Session.Write(&Index), Ok(true));

	let Contribution_Key =
		Cache::Key::Contribution::Fn(Version, Relative, Content, KINDS, ENUMS);

	let mut Part = Partial::ScanPartial::default();

	Part.Scanned = 1;

	let Contribution = Cache::Record::Contribution(
		&Contribution_Key,

		Version,

		Relative,

		Content,

		KINDS,

		ENUMS,

		Part,
	);

	assert_eq!(Session.Write(&Contribution), Ok(true));

	if Needs_Symbols {
		let Symbols_Key = Cache::Key::Symbols::Fn(Version, Relative, Content);

		let Symbols = Cache::Record::Symbols(
			&Symbols_Key,

			Version,

			Relative,

			Content,

			Vec::new(),

			Vec::new(),
		);

		assert_eq!(Session.Write(&Symbols), Ok(true));
	}
}

fn Orphan(
	Version: &str,

	Key: &str,

	Relative: &str,
) -> Store::Cache::FactScan::Record::Envelope {

	Store::Cache::FactScan::Record::Envelope {
		Schema: Hosted::FactScan::Schema.to_string(),

		Key: String::from(Key),

		Version: String::from(Version),

		Relative: String::from(Relative),

		Content_SHA256: String::from("orphan"),

		Kinds_SHA256: String::new(),

		Enums_SHA256: String::new(),

		Payload: b"orphan".to_vec(),
	}
}

fn Keys(
	Config: &Hosted::FactScan::Configuration::FactScanConfigurationRow,
) -> BBTreeSet<String> {

	Store::Cache::FactScan::Keys::Fn(Config)
		.expect("list keys")
		.into_iter()
		.collect()
}

#[test]
fn Per_Group_GC_Equivalence_And_Corrupt_Manifest_Isolation() {

	let Scratch = Scratch::New("index-gc-groups");

	let Base = Scratch.Config(true);

	let Version = Base.Version.clone();

	let Files = vec![
		(String::from("vs/base/common/a.ts"), String::from("hash-a"), true),

		(String::from("vs/editor/common/b.ts"), String::from("hash-b"), true),
	];

	let Classified: Vec<(
		Store::Cache::FactScan::Shard::FactScanShard,

		String,

		String,

		bool,
	)> = Files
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
		&Version, Classified, KINDS, ENUMS,
	);

	assert_eq!(Groups.len(), 2);

	let mut Union = Cache::Garbage_Collect::Reference::New(&Version);

	for (Relative, Content, Needs) in &Files {
		Union.Add_File(&Version, Relative, Content, *Needs, KINDS, ENUMS);
	}

	let mut Group_Union: BBTreeSet<String> = BBTreeSet::new();

	let mut Keep_By_Shard: bbtree::unsync::BBTreeMap<
		Store::Cache::FactScan::Shard::FactScanShard,

		bbtree::unsync::BBTreeSet<String>,

	> = bbtree::unsync::BBTreeMap::new();

	for (Shard, Each) in Groups.iter() {
		assert_eq!(Each.Keys().len(), 4);

		let mut Keys = bbtree::unsync::BBTreeSet::new();

		for Key in Each.Keys().iter() {
			Group_Union.insert(Key.clone());

			Keys.insert(Key.clone());
		}

		Keep_By_Shard.insert(*Shard, Keys);
	}

	let Union_Keys: BBTreeSet<String> = Union.Keys().iter().cloned().collect();

	assert_eq!(Group_Union, Union_Keys);

	// Seed the sharded cache: manifest in Other, file records in their groups,
	// one orphan record in each of the Base and Editor shards.
	let Manifest_Key = Cache::Key::Index_Manifest::Fn(&Version);

	{
		let Session = Store::Cache::FactScan::Shard::Session::Open(&Base)
			.expect("open shards");

		let Manifest = Cache::Record::Index_Manifest(
			&Manifest_Key,

			&Version,

			vec![
				String::from("vs/base/common/a.ts"),

				String::from("vs/editor/common/b.ts"),
			],
		);

		assert_eq!(Session.Write(&Manifest), Ok(true));

		Write_File(&Session, &Version, "vs/base/common/a.ts", "hash-a", true);

		Write_File(&Session, &Version, "vs/editor/common/b.ts", "hash-b", true);

		assert_eq!(
			Session.Write(&Orphan(
				&Version,

				"orphan-a",

				"vs/base/common/orphan.ts"
			)),

			Ok(true)
		);

		assert_eq!(
			Session.Write(&Orphan(
				&Version,

				"orphan-b",

				"vs/editor/common/orphan.ts"
			)),

			Ok(true)
		);

		assert_eq!(Session.Flush(), Ok(9));
	}

	let mut Shard_Keep = Keep_By_Shard.clone();

	{
		let mut Manifest_Keys = bbtree::unsync::BBTreeSet::new();

		Manifest_Keys.insert(Manifest_Key.clone());

		Shard_Keep.insert(
			Store::Cache::FactScan::Shard::FactScanShard::Other,

			Manifest_Keys,
		);
	}

	let Base_Shard = Store::Cache::FactScan::Shard::Configuration::Fn(
		&Base,

		Store::Cache::FactScan::Shard::FactScanShard::Base,
	);

	let Editor_Shard = Store::Cache::FactScan::Shard::Configuration::Fn(
		&Base,

		Store::Cache::FactScan::Shard::FactScanShard::Editor,
	);

	let Other_Shard = Store::Cache::FactScan::Shard::Configuration::Fn(
		&Base,

		Store::Cache::FactScan::Shard::FactScanShard::Other,
	);

	assert_eq!(Store::Cache::FactScan::Count::Fn(&Base_Shard), Ok(4));

	assert_eq!(Store::Cache::FactScan::Count::Fn(&Editor_Shard), Ok(4));

	assert_eq!(Store::Cache::FactScan::Count::Fn(&Other_Shard), Ok(1));

	// Per-shard GC removes only the two shard orphans; mutated shards get
	// compaction scheduler verdicts, untouched Other gets none.
	assert_eq!(
		Store::Cache::FactScan::Shard::Garbage_Collect::Fn(
			&Base,

			&Shard_Keep,

			0
		),

		Ok(2)
	);

	assert_eq!(Store::Cache::FactScan::Count::Fn(&Base_Shard), Ok(3));

	assert_eq!(Store::Cache::FactScan::Count::Fn(&Editor_Shard), Ok(3));

	assert_eq!(Store::Cache::FactScan::Count::Fn(&Other_Shard), Ok(1));

	assert!(
		Cache::Store::Report::Fn(
			&Base,

			Store::Cache::FactScan::Shard::FactScanShard::Base
		)
		.is_some()
	);

	assert!(
		Cache::Store::Report::Fn(
			&Base,

			Store::Cache::FactScan::Shard::FactScanShard::Editor
		)
		.is_some()
	);

	assert!(
		Cache::Store::Report::Fn(
			&Base,

			Store::Cache::FactScan::Shard::FactScanShard::Other
		)
		.is_none()
	);

	// Single-cache baseline with the same records and union keep set: GC
	// removes both orphans and the surviving key set equals the sharded union.
	let mut Single = Base.clone();

	Single.Directory = Scratch.Root.join("single");

	{
		let Session = Store::Cache::FactScan::Session::Open(&Single)
			.expect("open single");

		let Manifest = Cache::Record::Index_Manifest(
			&Manifest_Key,

			&Version,

			vec![
				String::from("vs/base/common/a.ts"),

				String::from("vs/editor/common/b.ts"),
			],
		);

		assert_eq!(Session.Write(&Manifest), Ok(true));

		for (Relative, Content, Needs) in &Files {
			let Index_Key = Cache::Key::Index::Fn(&Version, Relative);

			let Entry = Cache::Index::Entry {
				Stamp: Stamp(),

				Needs_Symbols: *Needs,

				Scanned: true,

				Skipped: false,
			};

			assert_eq!(
				Session.Write(&Cache::Record::Index(
					&Index_Key, &Version, Relative, Content, Entry,
				)),

				Ok(true)
			);

			let Contribution_Key = Cache::Key::Contribution::Fn(
				&Version, Relative, Content, KINDS, ENUMS,
			);

			let mut Part = Partial::ScanPartial::default();

			Part.Scanned = 1;

			assert_eq!(
				Session.Write(&Cache::Record::Contribution(
					&Contribution_Key,

					&Version,

					Relative,

					Content,

					KINDS,

					ENUMS,

					Part,
				)),

				Ok(true)
			);

			let Symbols_Key =
				Cache::Key::Symbols::Fn(&Version, Relative, Content);

			assert_eq!(
				Session.Write(&Cache::Record::Symbols(
					&Symbols_Key,

					&Version,

					Relative,

					Content,

					Vec::new(),

					Vec::new(),
				)),

				Ok(true)
			);
		}

		assert_eq!(
			Session.Write(&Orphan(
				&Version,

				"orphan-a",

				"vs/base/common/orphan.ts"
			)),

			Ok(true)
		);

		assert_eq!(
			Session.Write(&Orphan(
				&Version,

				"orphan-b",

				"vs/editor/common/orphan.ts"
			)),

			Ok(true)
		);

		assert_eq!(Session.Flush(), Ok(9));
	}

	assert_eq!(
		Store::Cache::FactScan::Garbage_Collect::Fn(&Single, Union.Keys(), 0),

		Ok(2)
	);

	let mut Shard_Union: BBTreeSet<String> = Keys(&Base_Shard);

	Shard_Union.extend(Keys(&Editor_Shard));

	Shard_Union.extend(Keys(&Other_Shard));

	assert_eq!(Keys(&Single), Shard_Union);

	assert_eq!(Keys(&Single).len(), 7);

	// Corrupt manifest in Other: standalone sharded GC skips (Ok(0)); grouped
	// per-shard GC still removes a new Base orphan using the per-shard keep
	// set, and Verify rebuilds the manifest from the valid shard indexes.
	{
		let Session = Store::Cache::FactScan::Shard::Session::Open(&Base)
			.expect("reopen shards");

		assert_eq!(
			Session.Write_Raw("", &Manifest_Key, b"corrupt manifest"),

			Ok(true)
		);

		assert_eq!(
			Session.Write(&Orphan(
				&Version,

				"orphan-c",

				"vs/base/common/orphan2.ts"
			)),

			Ok(true)
		);

		assert_eq!(Session.Flush(), Ok(2));
	}

	assert_eq!(Store::Cache::FactScan::Count::Fn(&Base_Shard), Ok(4));

	assert_eq!(Cache::Garbage_Collect::Fn(&Base, KINDS, ENUMS, 0), Ok(0));

	assert_eq!(Store::Cache::FactScan::Count::Fn(&Base_Shard), Ok(4));

	{
		let Session = Store::Cache::FactScan::Shard::Session::Open(&Base)
			.expect("open shards");

		let Removed = Cache::Store::Garbage_Collect::Collect_Grouped(
			&Session,

			&Shard_Keep,

			0,
		)
		.expect("grouped GC");

		assert_eq!(
			Removed
				.get(&Store::Cache::FactScan::Shard::FactScanShard::Base)
				.copied(),

			Some(1)
		);

		assert_eq!(
			Removed
				.get(&Store::Cache::FactScan::Shard::FactScanShard::Editor)
				.copied(),

			Some(0)
		);
	}

	assert_eq!(Store::Cache::FactScan::Count::Fn(&Base_Shard), Ok(3));

	let Repair = Cache::Migration::Verify(&Base).expect("verify repairs");

	assert!(Repair.Manifest_Repaired);

	assert_eq!(Repair.Paths, 2);

	assert_eq!(Repair.Index_Removed, 0);

	assert_eq!(Store::Cache::FactScan::Count::Fn(&Other_Shard), Ok(1));
}
