//! # Bundler::Cache::Tests: one isolated cache/output pair in a temporary directory

use std::path::PathBuf;

use super::*;

/// One isolated cache/output pair in a temporary directory.
struct Fixture {
	_Dir: tempfile::TempDir,

	Out: PathBuf,

	Context: Rest_Cache::Context,
}

fn Fixture() -> Fixture {
	let Root = tempfile::tempdir().expect("tempdir");

	let Cache = Root.path().join("cache");

	let Target = Root.path().join("target");

	let Out = Root.path().join("out");

	std::fs::create_dir_all(&Out).expect("out");

	let Context = Rest_Cache::Context::Explicit(&Cache, &Target);

	Fixture { _Dir: Root, Out, Context }
}

#[test]
fn Archive_Round_Trips_And_Rejects_Corruption() {
	let Files: Vec<(String, Vec<u8>)> = vec![
		(String::from("Main.js"), b"const A = 1;".to_vec()),
		(String::from("Main.js.map"), b"{\"version\":3}".to_vec()),
	];

	let Outputs: Vec<(String, String)> = Files
		.iter()
		.map(|(Relative, Bytes)| (Relative.clone(), Rest_Cache::Digest(Bytes)))
		.collect();

	let Dependencies = vec![(
		String::from("/work/src/Main.ts"),
		Rest_Cache::Digest(b"source"),
	)];

	let Identity = "a".repeat(64);

	let Encoded = Archive::Encode(&Identity, &Dependencies, &Outputs, &Files);

	let Decoded = Archive::Decode(&Encoded, &Identity).expect("decode");

	assert_eq!(Decoded.Dependencies, Dependencies);

	assert_eq!(Decoded.Outputs, Outputs);

	assert_eq!(Decoded.Files, Files);

	assert!(Archive::Decode(&Encoded, &"b".repeat(64)).is_none());

	let mut Trailing = Encoded.clone();

	Trailing.push(0);

	assert!(Archive::Decode(&Trailing, &Identity).is_none());

	let mut Altered = Outputs.clone();

	Altered[0].1 = Rest_Cache::Digest(b"other");

	let Other = Archive::Encode(&Identity, &Dependencies, &Altered, &Files);

	assert!(Archive::Decode(&Other, &Identity).is_none());

	let Missing_File =
		Archive::Encode(&Identity, &Dependencies, &Outputs, &Files[..1]);

	assert!(Archive::Decode(&Missing_File, &Identity).is_none());
}

#[test]
fn Identity_Changes_With_Entry_Options_Defines_And_Output_Layout() {
	let Entry = PathBuf::from("/work/src/Main.ts");

	let Out = PathBuf::from("/work/Target/Main.js");

	let Base = Base_Identity(&Options::Fn(Entry.clone(), Out.clone()))
		.expect("bundle identity");

	let CWD = PathBuf::from("/work");

	let Identity_One = Identity(&Base, &CWD, "Target", Some("Main.js"));

	let Identity_Two = Identity(&Base, &CWD, "Target", Some("Main.js"));

	assert_eq!(Identity_One, Identity_Two);

	assert_ne!(Identity_One, Identity(&Base, &CWD, "Other", Some("Main.js")));

	let mut Changed = Options::Fn(Entry, Out);

	Changed.Define = vec![(String::from("__DEV__"), String::from("true"))];

	let Defined = Base_Identity(&Changed).expect("defined identity");

	assert_ne!(Base, Defined);

	Changed.Define = vec![(String::from("__DEV__"), String::from("false"))];

	assert_ne!(Base_Identity(&Changed).expect("changed identity"), Defined);

	Changed.Minify = true;

	assert_ne!(Base_Identity(&Changed).expect("minified identity"), Defined);
}

/// The Rolldown identity is semantic: the Rest package version is not part of
/// it, so rebuilding or bumping the package version alone keeps warm bundles.
#[test]
fn Rolldown_Identity_Is_Semantic_Not_Package_Version() {
	let First = Rolldown_Identity().expect("rolldown identity");

	assert_eq!(Some(First), Rolldown_Identity());

	assert_eq!(First.split(';').next(), Some(GENERATOR));

	assert_eq!(GENERATOR, "rest-bundler/1");

	assert_eq!(SCHEMA, "land-rest-bundle/2");

	assert!(First.contains(";lock="), "{First}");

	assert!(First.contains(";rolldown="), "{First}");

	assert!(First.contains(";rest="), "{First}");
}

#[test]
fn Session_Hits_Restores_And_Rebuilds_On_Source_Change() {
	let F = Fixture();

	let Identity = "a".repeat(64);

	let Source = F.Out.parent().expect("root").join("Main.ts");

	let Source_Text = "const A = 1;\n";

	std::fs::write(&Source, Source_Text).expect("source");

	let Dependencies = vec![(
		Source.to_string_lossy().to_string(),
		Rest_Cache::Digest(Source_Text.as_bytes()),
	)];

	let Files: Vec<(String, Vec<u8>)> =
		vec![(String::from("Main.js"), b"const A = 1;".to_vec())];

	let Session_One = Session::With(F.Context.clone(), &Identity, &F.Out);

	assert!(matches!(Session_One.Begin(), Decision::Rebuild(Reason::Missing)));

	std::fs::write(F.Out.join("Main.js"), b"const A = 1;").expect("output");

	Session_One.Finish(&Files, Dependencies.clone());

	let Session_Two = Session::With(F.Context.clone(), &Identity, &F.Out);

	assert!(matches!(Session_Two.Begin(), Decision::Hit));

	std::fs::remove_file(F.Out.join("Main.js")).expect("remove");

	let Session_Three = Session::With(F.Context.clone(), &Identity, &F.Out);

	match Session_Three.Begin() {
		Decision::Restore(Restored) => {
			assert_eq!(Restored, Files);

			Session_Three.Restore(&Restored).expect("restore");
		},

		Other => panic!("expected restore, got {Other:?}"),
	}

	assert_eq!(
		std::fs::read(F.Out.join("Main.js")).expect("output"),
		b"const A = 1;"
	);

	std::fs::write(&Source, "const A = 2;\n").expect("source edit");

	let Session_Four = Session::With(F.Context.clone(), &Identity, &F.Out);

	assert!(matches!(
		Session_Four.Begin(),

		Decision::Rebuild(Reason::Source_Changed(Path))
			if Path == Source.to_string_lossy().to_string()
	));
}
