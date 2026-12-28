use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
	time::Duration,
};

use super::*;

/// One isolated cache/out pair in a temporary directory.
struct Fixture {

	_Dir:tempfile::TempDir,

	Cache:PathBuf,

	Out:PathBuf,

	Context:Context,
}

fn Fixture() -> Fixture {

	let Root = tempfile::tempdir().expect("tempdir");

	let Cache = Root.path().join("cache");

	let Out = Root.path().join("out");

	std::fs::create_dir_all(&Out).expect("out");

	let Context = Context::Explicit(&Cache, &Out);

	Fixture { _Dir:Root, Cache, Out, Context }
}

/// Run one compile through the cache session: `"hit"`, `"restore"` or
/// `"compile"`.
fn Run(Session:&Session, Code:&[u8]) -> &'static str {

	match Session.Begin() {
		Decision::Hit => "hit",

		Decision::Restore(Bytes) => {
			Session.Restore(&Bytes).expect("restore");

			"restore"
		},

		Decision::Compile => {
			Session.Finish(Code).expect("finish");

			"compile"
		},
	}
}

/// A source file path under the fixture's temp root; the file need not exist
/// because the cache keys the path and bytes only.
fn Source(At:&Path, Name:&str) -> PathBuf { At.join("src").join(Name) }

/// Rewrite one recorded row with an explicit last-used millisecond stamp.
fn Set_Used(Context:&Context, Path:&str, Used:u64) {

	let Rows = Read(&Context.Dir);

	let Entry = Rows.get(Path).expect("row");

	let Manager = Manager_For(Context);

	let Key =
		Hosted::Cache::Key::Key::Of(NAMESPACE, Path, FORMAT, &Entry.Input)
			.expect("manager key");

	Manager
		.Write_At(
			&Key,

			&Payload { Input:Entry.Input.clone(), Output:Entry.Output.clone() },

			Used,
		)
		.expect("rewrite row");
}

#[test]
fn Miss_Then_Hit_Then_Source_And_Format_Change_Miss() {

	let F = Fixture();

	let File = Source(F._Dir.path(), "Script.ts");

	let Out = F.Out.join("Script.js");

	let Session_One =
		Session::With(&F.Context, &File, &Out, None, b"const A = 1;\n")
			.expect("session");

	assert_eq!(Run(&Session_One, b"const A = 1;"), "compile");

	assert_eq!(std::fs::read(&Out).expect("output"), b"const A = 1;");

	assert_eq!(Run(&Session_One, b"const A = 1;"), "hit");

	let Stats = F.Context.Counters.Snapshot();

	assert_eq!(Stats.Misses, 1);

	assert_eq!(Stats.Hits, 1);

	assert_eq!(Stats.Repairs, 0);

	// Same output path, changed source bytes: a miss that recompiles.
	let Source_Two = b"const A = 2;\n";

	assert_eq!(
		Run(
			&Session::With(&F.Context, &File, &Out, None, Source_Two)
				.expect("session"),

			b"const A = 2;"
		),

		"compile"
	);

	assert_eq!(std::fs::read(&Out).expect("output"), b"const A = 2;");

	let Stats = F.Context.Counters.Snapshot();

	assert_eq!(Stats.Misses, 2);

	assert_eq!(Stats.Hits, 1);

	// Same source and path, different module format: a miss.
	let Session_Three =
		Session::With(&F.Context, &File, &Out, Some("esm"), Source_Two)
			.expect("session");

	assert_eq!(Run(&Session_Three, b"export const A = 2;"), "compile");

	assert_eq!(std::fs::read(&Out).expect("output"), b"export const A = 2;");

	assert_eq!(F.Context.Counters.Snapshot().Misses, 3);

	// An unrecognised format spelling is the preserve path, like `None`.
	let Session_Four =
		Session::With(&F.Context, &File, &Out, Some("other"), Source_Two)
			.expect("session");

	assert_eq!(Run(&Session_Four, b"const A = 2;"), "compile");

	assert_eq!(F.Context.Counters.Snapshot().Misses, 4);
}

#[test]
fn Missing_Or_Altered_Output_Repairs_From_Object() {

	let F = Fixture();

	let File = Source(F._Dir.path(), "Script.ts");

	let Out = F.Out.join("Script.js");

	let Code = b"exports.A = 1;\n";

	let Session =
		Session::With(&F.Context, &File, &Out, None, b"const A = 1;\n")
			.expect("session");

	assert_eq!(Run(&Session, Code), "compile");

	std::fs::remove_file(&Out).expect("remove output");

	assert_eq!(Run(&Session, Code), "restore");

	assert_eq!(std::fs::read(&Out).expect("output"), Code);

	assert_eq!(Run(&Session, Code), "hit");

	// Same length, different bytes: the digest check still repairs it.
	let Altered = b"exports.A = 9;\n";

	assert_eq!(Altered.len(), Code.len());

	std::fs::write(&Out, Altered).expect("alter output");

	assert_eq!(Run(&Session, Code), "restore");

	assert_eq!(std::fs::read(&Out).expect("output"), Code);

	let Stats = F.Context.Counters.Snapshot();

	assert_eq!(Stats.Misses, 1);

	assert_eq!(Stats.Repairs, 2);

	assert_eq!(Stats.Hits, 1);
}

#[test]
fn Corrupt_Object_Recompiles_And_Is_Replaced() {

	let F = Fixture();

	let File = Source(F._Dir.path(), "Script.ts");

	let Out = F.Out.join("Script.js");

	let First = b"exports.A = 1;\n";

	let Session =
		Session::With(&F.Context, &File, &Out, None, b"const A = 1;\n")
			.expect("session");

	assert_eq!(Run(&Session, First), "compile");

	std::fs::remove_file(&Out).expect("remove output");

	std::fs::write(Object_Path(&F.Cache, &Hash::Digest(First)), b"corrupt")
		.expect("corrupt");

	assert_eq!(Run(&Session, b"exports.A = 2;\n"), "compile");

	assert_eq!(std::fs::read(&Out).expect("output"), b"exports.A = 2;\n");

	assert_eq!(Run(&Session, b"exports.A = 2;\n"), "hit");

	let Stats = F.Context.Counters.Snapshot();

	assert_eq!(Stats.Misses, 1);

	assert_eq!(Stats.Repairs, 1);

	assert_eq!(Stats.Hits, 1);
}

#[test]
fn New_Out_Root_Restores_From_Object_Without_Compiling() {

	let Root = tempfile::tempdir().expect("tempdir");

	let Cache = Root.path().join("cache");

	let File = Source(Root.path(), "Script.ts");

	let Source_Bytes = b"export const A = 1;\n";

	let Code = b"const A = 1;\nexport { A };\n";

	let Out_A = Root.path().join("out-a");

	std::fs::create_dir_all(&Out_A).expect("out-a");

	let Context_A = Context::Explicit(&Cache, &Out_A);

	assert_eq!(
		Run(
			&Session::With(
				&Context_A,

				&File,

				&Out_A.join("Nested").join("Script.js"),

				None,

				Source_Bytes
			)
			.expect("session a"),

			Code
		),

		"compile"
	);

	assert_eq!(Context_A.Counters.Snapshot().Misses, 1);

	// A different OUT_DIR over the same cache: the row key is relative, so the
	// object restores the output instead of recompiling.
	let Out_B = Root.path().join("out-b");

	std::fs::create_dir_all(&Out_B).expect("out-b");

	let Context_B = Context::Explicit(&Cache, &Out_B);

	let Target_B = Out_B.join("Nested").join("Script.js");

	assert_eq!(
		Run(
			&Session::With(&Context_B, &File, &Target_B, None, Source_Bytes)
				.expect("session b"),

			Code
		),

		"restore"
	);

	assert_eq!(std::fs::read(&Target_B).expect("output b"), Code);

	let Stats = Context_B.Counters.Snapshot();

	assert_eq!(Stats.Misses, 0);

	assert_eq!(Stats.Repairs, 1);

	assert_eq!(Stats.Hits, 0);
}

#[test]
fn Corrupt_Record_Degrades_To_Miss_And_Is_Rewritten() {

	let F = Fixture();

	std::fs::create_dir_all(&F.Cache).expect("cache");

	// A retired manifest file is an unknown inert file, never read.
	let Retired = F.Cache.join("manifest.tsv");

	std::fs::write(&Retired, "not a manifest\n").expect("garbage manifest");

	let File = Source(F._Dir.path(), "Script.ts");

	let Out = F.Out.join("Script.js");

	let Session =
		Session::With(&F.Context, &File, &Out, None, b"const A = 1;\n")
			.expect("session");

	assert_eq!(Run(&Session, b"const A = 1;"), "compile");

	assert_eq!(std::fs::read(&Out).expect("output"), b"const A = 1;");

	assert_eq!(Run(&Session, b"const A = 1;"), "hit");

	assert_eq!(F.Context.Counters.Snapshot().Misses, 1);

	assert_eq!(F.Context.Counters.Snapshot().Hits, 1);

	// A corrupt manager entry is a miss that recompiles and rewrites it.
	let Manager_Key = Manager_Key(&Session.Key).expect("manager key");

	let Entry_Path = F.Cache.join(Manager_Key.Relative_Path());

	std::fs::write(&Entry_Path, b"not a cache entry").expect("corrupt entry");

	assert_eq!(Run(&Session, b"const A = 1;"), "compile");

	assert_eq!(F.Context.Counters.Snapshot().Misses, 2);

	assert_eq!(Run(&Session, b"const A = 1;"), "hit");

	assert_eq!(F.Context.Counters.Snapshot().Hits, 2);

	assert!(std::fs::read(&Retired).is_ok(), "unknown files are untouched");
}

#[test]
fn Records_Round_Trip_Through_Manager_And_Ignore_Invalid_Payloads() {

	let F = Fixture();

	let A = Session::With(
		&F.Context,

		&Source(F._Dir.path(), "A.ts"),

		&F.Out.join("a.js"),

		None,

		b"const A = 1;\n",
	)
	.expect("session a");

	assert_eq!(Run(&A, b"const A = 1;"), "compile");

	let B = Session::With(
		&F.Context,

		&Source(F._Dir.path(), "B.ts"),

		&F.Out.join("b.js"),

		None,

		b"const B = 1;\n",
	)
	.expect("session b");

	assert_eq!(Run(&B, b"const B = 1;"), "compile");

	let Rows = Read(&F.Cache);

	assert_eq!(Rows.len(), 2);

	assert_eq!(
		Rows.get("a.js").map(|Entry| Entry.Output.clone()),

		Some(Hash::Digest(b"const A = 1;"))
	);

	assert_eq!(
		Rows.get("b.js").map(|Entry| Entry.Output.clone()),

		Some(Hash::Digest(b"const B = 1;"))
	);

	let Manager = Manager_For(&F.Context);

	let Key_A = Manager_Key(&A.Key).expect("key a");

	// Invalid digest shapes and wrongly typed payloads are ignored.
	Manager
		.Write(
			&Key_A,

			&serde_json::json!({"Input":"not-hex","Output":"not-hex"}),
		)
		.expect("write invalid");

	let Rows = Read(&F.Cache);

	assert_eq!(Rows.len(), 1);

	assert!(Rows.contains_key("b.js"));

	Manager
		.Write(&Key_A, &serde_json::json!({"Input":7}))
		.expect("write wrong type");

	assert_eq!(Read(&F.Cache).len(), 1);
}

#[test]
fn Stale_Temps_Are_Pruned_And_Unknown_Files_Kept() {

	let F = Fixture();

	let Objects = F.Cache.join(OBJECTS);

	std::fs::create_dir_all(&Objects).expect("objects");

	let Stale_Manifest = F.Cache.join(format!("{TEMP_PREFIX}old-manifest"));

	let Stale_Object = Objects.join(format!("{TEMP_PREFIX}old-object"));

	let Keep_Manifest = F.Cache.join("keep.txt");

	let Keep_Object = Objects.join("keep.txt");

	for Path in [&Stale_Manifest, &Stale_Object, &Keep_Manifest, &Keep_Object] {
		std::fs::write(Path, b"x").expect("write");
	}

	let mut Context = F.Context.clone();

	Context.Limits.Temp_Grace = Duration::ZERO;

	let Out = F.Out.join("Script.js");

	assert_eq!(
		Run(
			&Session::With(
				&Context,

				&Source(F._Dir.path(), "Script.ts"),

				&Out,

				None,

				b"const A = 1;\n"
			)
			.expect("session"),

			b"const A = 1;"
		),

		"compile"
	);

	assert!(!Stale_Manifest.exists());

	assert!(!Stale_Object.exists());

	assert!(Keep_Manifest.exists());

	assert!(Keep_Object.exists());

	let Stats = Context.Counters.Snapshot();

	assert_eq!(Stats.Temps, 2);

	assert_eq!(Stats.Pruned, 2);
}

#[test]
fn Young_Temps_Are_Kept_Within_Grace() {

	let F = Fixture();

	std::fs::create_dir_all(&F.Cache).expect("cache");

	let Young = F.Cache.join(format!("{TEMP_PREFIX}young"));

	std::fs::write(&Young, b"x").expect("write");

	let mut Context = F.Context.clone();

	Context.Limits.Temp_Grace = Duration::from_secs(3_600);

	let Out = F.Out.join("Script.js");

	assert_eq!(
		Run(
			&Session::With(
				&Context,

				&Source(F._Dir.path(), "Script.ts"),

				&Out,

				None,

				b"const A = 1;\n"
			)
			.expect("session"),

			b"const A = 1;"
		),

		"compile"
	);

	assert!(Young.exists());

	assert_eq!(Context.Counters.Snapshot().Temps, 0);
}

#[test]
fn Max_Entries_Evicts_Oldest_Row_And_Orphan_Object() {

	let Root = tempfile::tempdir().expect("tempdir");

	let Cache = Root.path().join("cache");

	let Out = Root.path().join("out");

	std::fs::create_dir_all(&Out).expect("out");

	let mut Context = Context::Explicit(&Cache, &Out);

	Context.Limits.Max_Entries = 2;

	Context.Limits.Temp_Grace = Duration::ZERO;

	for Index in 0..3u32 {
		let Output = Out.join(format!("M{Index}.js"));

		let Source_Bytes = format!("const M{Index} = {Index};\n");

		let Code = format!("const M{Index} = {Index};");

		assert_eq!(
			Run(
				&Session::With(
					&Context,

					&Source(Root.path(), &format!("M{Index}.ts")),

					&Output,

					None,

					Source_Bytes.as_bytes(),
				)
				.expect("session"),

				Code.as_bytes()
			),

			"compile"
		);
	}

	let Entries = Read(&Cache);

	assert_eq!(Entries.len(), 2);

	assert!(Entries.contains_key("M1.js"));

	assert!(Entries.contains_key("M2.js"));

	assert!(!Entries.contains_key("M0.js"));

	// The evicted row's object is removed, kept rows keep theirs, and no
	// output file is ever deleted.
	assert!(!Object_Path(&Cache, &Hash::Digest(b"const M0 = 0;")).exists());

	assert!(Object_Path(&Cache, &Hash::Digest(b"const M1 = 1;")).exists());

	assert!(Object_Path(&Cache, &Hash::Digest(b"const M2 = 2;")).exists());

	for Index in 0..3u32 {
		assert!(Out.join(format!("M{Index}.js")).exists());
	}

	let Stats = Context.Counters.Snapshot();

	assert_eq!(Stats.Evicted, 1);

	assert_eq!(Stats.Objects, 1);

	assert_eq!(Stats.Pruned, 2);
}

#[test]
fn Max_Age_Evicts_Stale_Row_And_Orphan_Object() {

	let F = Fixture();

	let Old_File = Source(F._Dir.path(), "Old.ts");

	let Old_Out = F.Out.join("Old.js");

	let Old_Code = b"const Old = 1;";

	assert_eq!(
		Run(
			&Session::With(
				&F.Context,

				&Old_File,

				&Old_Out,

				None,

				b"const Old = 1;\n",
			)
			.expect("session"),

			Old_Code
		),

		"compile"
	);

	// Age the row to the epoch so the default age cap would evict it; a
	// one-second cap then makes the next commit collect it.
	Set_Used(&F.Context, "Old.js", 0);

	let mut Context = F.Context.clone();

	Context.Limits.Max_Age = Some(Duration::from_secs(1));

	Context.Limits.Temp_Grace = Duration::ZERO;

	let New_Out = F.Out.join("New.js");

	assert_eq!(
		Run(
			&Session::With(
				&Context,

				&Source(F._Dir.path(), "New.ts"),

				&New_Out,

				None,

				b"const New = 2;\n"
			)
			.expect("session"),

			b"const New = 2;"
		),

		"compile"
	);

	let Entries = Read(&F.Cache);

	assert_eq!(Entries.len(), 1);

	assert!(Entries.contains_key("New.js"));

	assert!(!Object_Path(&F.Cache, &Hash::Digest(Old_Code)).exists());

	assert!(Old_Out.exists());

	let Stats = Context.Counters.Snapshot();

	assert_eq!(Stats.Evicted, 1);

	assert_eq!(Stats.Objects, 1);
}

#[test]
fn Busy_Lock_Still_Writes_Output_And_Records_Atomically() {

	let F = Fixture();

	std::fs::create_dir_all(&F.Cache).expect("cache");

	let Held = Hosted::Cache::Lock::Acquire(
		&F.Cache,

		Hosted::Cache::Manager::Lock_File,

		Duration::ZERO,

		Duration::from_secs(60),
	)
	.expect("hold lock");

	let mut Context = F.Context.clone();

	Context.Limits.Lock_Wait = Duration::ZERO;

	let File = Source(F._Dir.path(), "Script.ts");

	let Out = F.Out.join("Script.js");

	assert_eq!(
		Run(
			&Session::With(&Context, &File, &Out, None, b"const A = 1;\n")
				.expect("session"),

			b"const A = 1;"
		),

		"compile"
	);

	assert_eq!(std::fs::read(&Out).expect("output"), b"const A = 1;");

	assert!(Read(&F.Cache).contains_key("Script.js"));

	assert_eq!(Context.Counters.Snapshot().Misses, 1);

	let Second = Session::With(&Context, &File, &Out, None, b"const A = 1;\n")
		.expect("session");

	assert_eq!(Run(&Second, b"const A = 1;"), "hit");

	drop(Held);

	assert_eq!(Run(&Second, b"const A = 1;"), "hit");

	let Stats = Context.Counters.Snapshot();

	assert_eq!(Stats.Misses, 1);

	assert_eq!(Stats.Hits, 2);
}

#[test]
fn Hit_Refreshes_Stale_Last_Used_When_Allowed() {

	let F = Fixture();

	let File = Source(F._Dir.path(), "Script.ts");

	let Out = F.Out.join("Script.js");

	let mut Context = F.Context.clone();

	Context.Limits.Refresh = Duration::ZERO;

	let Session = Session::With(&Context, &File, &Out, None, b"const A = 1;\n")
		.expect("session");

	assert_eq!(Run(&Session, b"const A = 1;"), "compile");

	Set_Used(&F.Context, "Script.js", 1);

	assert_eq!(Run(&Session, b"const A = 1;"), "hit");

	assert!(
		Read(&F.Cache).get("Script.js").expect("row").Used > 1,

		"hit refresh updates last-used"
	);
}
