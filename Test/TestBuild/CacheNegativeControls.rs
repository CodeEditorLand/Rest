//! # Test::TestBuild::CacheNegativeControls: content-addressed compile-cache negative controls
//!
//! ## Contract
//!
//! - `Key_Changes_With_Configuration_Path_And_Source`: the compile-cache key is
//!   deterministic and changes with the configuration digest, module path and
//!   source bytes.
//! - `Load_Misses_On_Cold_Stale_CorruptAndPoisoned_Records`: a cold cache, a
//!   stale key, truncated entry bytes, a wrongly typed payload, a poisoned
//!   payload whose code or map digest disagrees with its bytes and a foreign
//!   slot entry are all misses (`Ok(false)`) that never write or overwrite the
//!   destination; a verified store round-trips code and map.
//! - `Interrupted_Write_And_Eviction_Miss_Until_Stored_Again`: a stale temp
//!   sibling is ignored while the entry exists, losing the entry leaves only
//!   the temp and misses, collection sweeps the temp, and an evicted entry
//!   misses until `Store` records it again.
//! - `MUST` use temporary directories only.

#[test]
fn Key_Changes_With_Configuration_Path_And_Source() {

	let Base =
		Cache::Key("config-a", "vs/x/test.js", b"const value: number = 1;\n");

	assert_eq!(
		Base,

		Cache::Key("config-a", "vs/x/test.js", b"const value: number = 1;\n")
	);

	assert_ne!(
		Base,

		Cache::Key("config-b", "vs/x/test.js", b"const value: number = 1;\n")
	);

	assert_ne!(
		Base,

		Cache::Key("config-a", "vs/x/other.js", b"const value: number = 1;\n")
	);

	assert_ne!(
		Base,

		Cache::Key("config-a", "vs/x/test.js", b"const value: number = 2;\n")
	);
}

#[test]
fn Load_Misses_On_Cold_Stale_CorruptAndPoisoned_Records() {

	let Temp = tempfile::tempdir().expect("tempdir");

	let Root = Temp.path();

	let Out = Root.join("Out");

	let Out_Text = Out.to_string_lossy().into_owned();

	let Destination = Root.join("compiled").join("module.js");

	let Code = "const value = 1;\n";

	let Map = "{\"version\":3}\n";

	let Source = b"const value: number = 1;\n";

	let Key = Cache::Key("config-a", "vs/x/test.js", Source);

	// Cold: a miss never writes or creates the destination.
	assert!(!Cache::Load(&Out_Text, &Key, &Destination).expect("cold load"));

	assert!(!Destination.exists());

	// Store a verified code/map pair, then Load restores both bytes.
	Write_Destination(&Destination, Code, Some(Map));

	Cache::Store(&Out_Text, &Key, &Destination).expect("store");

	Write_Destination(&Destination, "stale destination\n", Some("stale map\n"));

	assert!(Cache::Load(&Out_Text, &Key, &Destination).expect("verified load"));

	assert_eq!(fs::read_to_string(&Destination).expect("code"), Code);

	assert_eq!(
		fs::read_to_string(format!("{}.map", Destination.display()))
			.expect("map"),

		Map
	);

	// Stale keys (configuration, path or source change) are misses and never
	// overwrite an existing destination.
	Write_Destination(&Destination, "keep destination\n", Some("keep map\n"));

	for Stale in [
		Cache::Key("config-b", "vs/x/test.js", Source),

		Cache::Key("config-a", "vs/x/other.js", Source),

		Cache::Key("config-a", "vs/x/test.js", b"const value: number = 2;\n"),
	] {
		assert!(
			!Cache::Load(&Out_Text, &Stale, &Destination).expect("stale load")
		);

		assert_eq!(
			fs::read_to_string(&Destination).expect("code"),

			"keep destination\n"
		);

		assert_eq!(
			fs::read_to_string(format!("{}.map", Destination.display()))
				.expect("map"),

			"keep map\n"
		);
	}

	// Truncated entry bytes are corrupt and miss without touching the
	// destination; storing the destination again heals the entry.
	let Entry = Entry_Path(&Out_Text, &Key);

	fs::write(&Entry, b"{\"Schema\":\"land.cache-entry/1\"")
		.expect("truncate entry");

	assert!(
		!Cache::Load(&Out_Text, &Key, &Destination).expect("corrupt entry")
	);

	assert_eq!(
		fs::read_to_string(&Destination).expect("code"),

		"keep destination\n"
	);

	Write_Destination(&Destination, Code, Some(Map));

	Cache::Store(&Out_Text, &Key, &Destination).expect("restore store");

	// A wrongly typed payload is corrupt and misses.
	let Manager = Manager_Of(&Out_Text);

	let Cache_Key = Entry_Key(&Key);

	Manager
		.Write(&Cache_Key, &serde_json::json!({"Code":7}))
		.expect("wrong type");

	assert!(
		!Cache::Load(&Out_Text, &Key, &Destination).expect("wrong type load")
	);

	// A poisoned payload whose code digest disagrees with its bytes misses.
	Manager
		.Write(
			&Cache_Key,

			&serde_json::json!({
				"Code":"poisoned",
				"Code_Digest":"not-the-digest",
				"Map":null,
				"Map_Digest":""
			}),
		)
		.expect("poisoned code");

	assert!(
		!Cache::Load(&Out_Text, &Key, &Destination)
			.expect("poisoned code load")
	);

	// A poisoned payload whose map digest disagrees with its map bytes misses.
	let Good_Code_Digest = Hosted::Digest::Bytes::Fn(b"poisoned map code");

	Manager
		.Write(
			&Cache_Key,

			&serde_json::json!({
				"Code":"poisoned map code",
				"Code_Digest":Good_Code_Digest,
				"Map":"poisoned map",
				"Map_Digest":"not-the-map-digest"
			}),
		)
		.expect("poisoned map");

	assert!(
		!Cache::Load(&Out_Text, &Key, &Destination).expect("poisoned map load")
	);

	// A foreign slot entry copied over this key's slot is stale and misses.
	let Other_Key = Cache::Key("config-a", "vs/x/other.js", b"other source");

	let Other_Destination = Root.join("other").join("other.js");

	Write_Destination(&Other_Destination, "other code\n", None);

	Cache::Store(&Out_Text, &Other_Key, &Other_Destination)
		.expect("store other");

	fs::copy(Entry_Path(&Out_Text, &Other_Key), &Entry).expect("poison slot");

	Write_Destination(&Destination, "untouched\n", None);

	assert!(
		!Cache::Load(&Out_Text, &Key, &Destination).expect("foreign slot load")
	);

	assert_eq!(fs::read_to_string(&Destination).expect("code"), "untouched\n");
}

#[test]
fn Interrupted_Write_And_Eviction_Miss_Until_Stored_Again() {

	let Temp = tempfile::tempdir().expect("tempdir");

	let Root = Temp.path();

	let Out = Root.join("Out");

	let Out_Text = Out.to_string_lossy().into_owned();

	let Destination = Root.join("compiled").join("module.js");

	let Code = "const value = 1;\n";

	let Map = "{\"version\":3}\n";

	let Key =
		Cache::Key("config-a", "vs/x/test.js", b"const value: number = 1;\n");

	Write_Destination(&Destination, Code, Some(Map));

	Cache::Store(&Out_Text, &Key, &Destination).expect("store");

	let Entry = Entry_Path(&Out_Text, &Key);

	let Parent = Entry.parent().expect("entry parent").to_path_buf();

	let Temp_Entry = Parent.join(format!(
		"{}interrupted.tmp",

		Hosted::Cache::Manager::Temp_Prefix
	));

	// A stale temp sibling is ignored while the published entry exists.
	fs::write(&Temp_Entry, b"{\"partial\":").expect("write temp sibling");

	assert!(
		Cache::Load(&Out_Text, &Key, &Destination).expect("load with temp")
	);

	// An interrupted publish that left only the temp is cold and never touches
	// the destination.
	fs::remove_file(&Entry).expect("remove entry");

	Write_Destination(&Destination, "untouched\n", None);

	assert!(!Cache::Load(&Out_Text, &Key, &Destination).expect("temp only"));

	assert_eq!(fs::read_to_string(&Destination).expect("code"), "untouched\n");

	// Collection sweeps the stale temp; the cache is still cold.
	let mut Limits = Hosted::Cache::Limits::default();

	Limits.Max_Entries = 0;

	Limits.Max_Age = None;

	Limits.Max_Bytes = None;

	Limits.Temp_Grace = std::time::Duration::ZERO;

	let Manager = Hosted::Cache::Manager::Manager::New(
		Cache::Directory(&Out_Text),

		Hosted::Cache::Policy::CachePolicyRow::Persistent().With_Limits(Limits),
	);

	let After = Manager.Collect();

	assert_eq!(After.Temps_Removed, 1);

	assert!(!Temp_Entry.exists());

	assert!(
		!Cache::Load(&Out_Text, &Key, &Destination).expect("collected temp")
	);

	// Store records the destination again; an evicted entry misses until
	// stored again.
	Write_Destination(&Destination, Code, Some(Map));

	Cache::Store(&Out_Text, &Key, &Destination).expect("store again");

	assert!(Cache::Load(&Out_Text, &Key, &Destination).expect("load stored"));

	assert_eq!(
		Manager.Evict(&Entry_Key(&Key)),

		Hosted::Cache::Manager::Evict::Removed
	);

	Write_Destination(&Destination, "untouched\n", None);

	assert!(!Cache::Load(&Out_Text, &Key, &Destination).expect("evicted load"));

	assert_eq!(fs::read_to_string(&Destination).expect("code"), "untouched\n");

	Write_Destination(&Destination, Code, Some(Map));

	Cache::Store(&Out_Text, &Key, &Destination)
		.expect("restore after eviction");

	assert!(Cache::Load(&Out_Text, &Key, &Destination).expect("restored load"));
}

fn Manager_Of(Out: &str) -> Hosted::Cache::Manager::Manager {

	let Root = Cache::Directory(Out);

	let mut Limits = Hosted::Cache::Limits::default();

	Limits.Max_Entries = 0;

	Limits.Max_Age = None;

	Limits.Max_Bytes = None;

	Hosted::Cache::Manager::Manager::New(
		Root,

		Hosted::Cache::Policy::CachePolicyRow::Persistent().With_Limits(Limits),
	)
}

fn Entry_Key(Key: &str) -> Hosted::Cache::Key::Key {

	let Producer = format!("land-test-compile/{}", Cache::Schema);

	Hosted::Cache::Key::Key::Of(Cache::Namespace, Key, &Producer, Key)
		.expect("valid compile cache key")
}

fn Entry_Path(Out: &str, Key: &str) -> PathBuf {

	Cache::Directory(Out).join(Entry_Key(Key).Relative_Path())
}

fn Write_Destination(Destination: &Path, Code: &str, Map: Option<&str>) {

	if let Some(Parent) = Destination.parent() {
		fs::create_dir_all(Parent).expect("destination parent");
	}

	fs::write(Destination, Code).expect("write destination");

	let Map_Path = format!("{}.map", Destination.display());

	match Map {
		Some(Text) => {
			fs::write(&Map_Path, Text).expect("write destination map")
		},

		None => {
			let _ = fs::remove_file(&Map_Path);
		},
	}
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use LibraryRest::Test::Build::Cache;
