use super::{Incremental, *};
use crate::Compiler::BuildCache::Cache as Rest_Cache;

/// One isolated extension staging root and explicit cache directory.
struct Fixture {
	_Dir:tempfile::TempDir,

	Target:PathBuf,

	Paths:Layout::Struct,

	Context:Rest_Cache::Context,
}

impl Fixture {
	fn New(Name:&str, Package:&str, Sources:&[(&str, &str)]) -> Self {
		let Root = tempfile::tempdir().expect("tempdir");

		let Target = Root.path().join("target");

		let Extension = Target.join("extensions").join(Name);

		let Source = Extension.join("src");

		std::fs::create_dir_all(&Source).expect("source dir");

		std::fs::write(Extension.join("package.json"), Package)
			.expect("package.json");

		for &(File, Text) in Sources {
			let At = Source.join(File);

			if let Some(Parent) = At.parent() {
				std::fs::create_dir_all(Parent).expect("source parent");
			}

			std::fs::write(&At, Text).expect("source file");
		}

		let Leaked:&'static str =
			Box::leak(Target.to_string_lossy().into_owned().into_boxed_str());

		let Paths = Layout::Struct {
			Dependency:"",

			Extension:"extensions",

			Out:"out",

			Source:"",

			Target:Leaked,
		};

		let Cache = Root.path().join("cache");

		let Context = Rest_Cache::Context::Explicit(&Cache, &Target);

		Self { _Dir:Root, Target, Paths, Context }
	}

	fn Extension(&self, Name:&str) -> PathBuf {
		self.Target.join("extensions").join(Name)
	}

	async fn Compile(&self) {
		Run(&self.Paths, Some(&self.Context)).await.expect("extension compile");
	}
}

/// Assert emitted text is CommonJS: no top-level ESM statement and an exports
/// assignment.
fn Assert_CommonJs(Bytes:&[u8], Label:&str) {
	let Text = std::str::from_utf8(Bytes).expect("utf8 output");

	let Has_Esm = Text.lines().any(|Line| {
		let Line = Line.trim_start();

		Line.starts_with("import ")
			|| Line.starts_with("import{")
			|| Line.starts_with("import*")
			|| Line.starts_with("export ")
			|| Line.starts_with("export{")
			|| Line.starts_with("export*")
	});

	assert!(!Has_Esm, "{Label} is still ESM: {Text}");

	assert!(
		Text.contains("exports") || Text.contains("module.exports"),
		"{Label} assigns CommonJS exports: {Text}"
	);
}

#[tokio::test]
async fn Miss_Then_Hit_Then_Source_Change_Miss() {
	let F = Fixture::New(
		"demo",
		r#"{"name":"demo","main":"./out/main"}"#,
		&[
			("main.ts", "export const Value = 1;\n"),
			("util.ts", "export const Helper = 2;\n"),
		],
	);

	F.Compile().await;

	let Main = F.Extension("demo").join("out").join("main.js");

	let Util = F.Extension("demo").join("out").join("util.js");

	assert!(Main.is_file(), "main output written");

	assert!(Util.is_file(), "sibling output written");

	let Main_First = std::fs::read(&Main).expect("read main");

	let Util_First = std::fs::read(&Util).expect("read util");

	Assert_CommonJs(&Main_First, "main");

	Assert_CommonJs(&Util_First, "util");

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 1);

	assert_eq!(Stats.Hits, 0);

	assert_eq!(Stats.Repairs, 0);

	// Unchanged source, options and generator with verified outputs: a hit
	// skips both compile and Rolldown and does not rewrite the files.
	let Modified = std::fs::metadata(&Main)
		.expect("main metadata")
		.modified()
		.expect("main mtime");

	F.Compile().await;

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Hits, 1);

	assert_eq!(Stats.Misses, 1);

	assert_eq!(Stats.Repairs, 0);

	assert_eq!(std::fs::read(&Main).expect("read main"), Main_First);

	assert_eq!(std::fs::read(&Util).expect("read util"), Util_First);

	assert_eq!(
		std::fs::metadata(&Main)
			.expect("main metadata")
			.modified()
			.expect("main mtime"),
		Modified,
		"hit leaves the output untouched"
	);

	// A source change invalidates the fingerprint and recompiles/reconverts.
	let Source = F.Extension("demo").join("src").join("main.ts");

	std::fs::write(&Source, "export const Value = 3;\n")
		.expect("rewrite source");

	F.Compile().await;

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 2);

	assert_eq!(Stats.Hits, 1);

	assert_eq!(Stats.Repairs, 0);

	let Main_Second = std::fs::read(&Main).expect("read changed main");

	assert_ne!(Main_Second, Main_First);

	Assert_CommonJs(&Main_Second, "changed main");

	assert!(
		String::from_utf8_lossy(&Main_Second).contains('3'),
		"changed source value is emitted"
	);

	assert_eq!(std::fs::read(&Util).expect("read util"), Util_First);
}

#[tokio::test]
async fn Missing_Or_Altered_Output_Repairs_From_Tree_Object() {
	let F = Fixture::New(
		"repair",
		r#"{"name":"repair","main":"./out/main"}"#,
		&[
			("main.ts", "export const Value = 1;\n"),
			("util.ts", "export const Helper = 2;\n"),
		],
	);

	F.Compile().await;

	let Out = F.Extension("repair").join("out");

	let Main = Out.join("main.js");

	let Util = Out.join("util.js");

	let Main_Bytes = std::fs::read(&Main).expect("read main");

	let Util_Bytes = std::fs::read(&Util).expect("read util");

	// A missing output restores every expected file from the verified tree
	// object without compiling or running Rolldown.
	std::fs::remove_file(&Main).expect("remove main");

	F.Compile().await;

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 1);

	assert_eq!(Stats.Repairs, 1);

	assert_eq!(Stats.Hits, 0);

	assert_eq!(std::fs::read(&Main).expect("restored main"), Main_Bytes);

	assert_eq!(std::fs::read(&Util).expect("restored util"), Util_Bytes);

	// Same-length altered bytes are still detected and repaired.
	let Altered = vec![b'x'; Util_Bytes.len()];

	assert_eq!(Altered.len(), Util_Bytes.len());

	std::fs::write(&Util, &Altered).expect("alter util");

	F.Compile().await;

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 1);

	assert_eq!(Stats.Repairs, 2);

	assert_eq!(Stats.Hits, 0);

	assert_eq!(std::fs::read(&Util).expect("repaired util"), Util_Bytes);

	F.Compile().await;

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 1);

	assert_eq!(Stats.Repairs, 2);

	assert_eq!(Stats.Hits, 1);
}

#[tokio::test]
async fn Main_And_Browser_Share_One_Tree_Cache_Row() {
	let F = Fixture::New(
		"both",
		r#"{"name":"both","main":"./out/main","browser":"./out/browser"}"#,
		&[
			("main.ts", "export const Main = 1;\n"),
			("browser.ts", "export const Browser = 2;\n"),
		],
	);

	F.Compile().await;

	let Out = F.Extension("both").join("out");

	assert!(Out.join("main.js").is_file());

	assert!(Out.join("browser.js").is_file());

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 1, "one tree row, not one per entry");

	F.Compile().await;

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Hits, 1);

	assert_eq!(Stats.Misses, 1);
}

#[tokio::test]
async fn Extra_Js_Falls_Back_To_Scan_And_Convert() {
	let F = Fixture::New(
		"extra",
		r#"{"name":"extra","main":"./out/main"}"#,
		&[("main.ts", "export const Value = 1;\n")],
	);

	F.Compile().await;

	let Out = F.Extension("extra").join("out");

	let Extra = Out.join("extra.js");

	// A non-compiled `.js` under the output tree makes the tree uncacheable;
	// the existing scan-and-convert path still converts its ESM.
	std::fs::write(&Extra, "export const Extra = 2;\n").expect("extra js");

	let Before = F.Context.Stats();

	F.Compile().await;

	let After = F.Context.Stats();

	assert_eq!(After, Before, "uncacheable tree bypasses the cache");

	let Text = std::fs::read(&Extra).expect("read extra");

	Assert_CommonJs(&Text, "extra js");
}

#[tokio::test]
async fn Stale_Prebuilt_Esm_Without_Source_Is_Still_Converted() {
	let F =
		Fixture::New("stale", r#"{"name":"stale","main":"./out/main"}"#, &[]);

	std::fs::remove_dir_all(F.Extension("stale").join("src"))
		.expect("remove empty source root");

	let Out = F.Extension("stale").join("out");

	std::fs::create_dir_all(&Out).expect("stale out");

	std::fs::write(
		Out.join("main.js"),
		"export const Stale = 1;\nimport * as path from \"path\";\n",
	)
	.expect("stale main");

	F.Compile().await;

	let Text = std::fs::read(Out.join("main.js")).expect("read stale main");

	Assert_CommonJs(&Text, "stale main");

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 0);

	assert_eq!(Stats.Hits, 0);

	assert_eq!(Stats.Repairs, 0);
}

#[test]
fn Archive_Round_Trip_And_Rejects_Unsafe_Paths() {
	let Files = vec![
		("a.js".to_string(), b"exports.A = 1;\n".to_vec()),
		("sub/b.js".to_string(), b"exports.B = 2;\n".to_vec()),
	];

	let Encoded = Incremental::Encode(&Files);

	assert_eq!(Incremental::Decode(&Encoded), Some(Files));

	// Truncated archives and foreign bytes are rejected.
	assert!(Incremental::Decode(&Encoded[..Encoded.len() - 1]).is_none());

	assert!(Incremental::Decode(b"not an archive").is_none());

	for Bad in ["../evil.js", "/abs.js", "a\\b.js", "C:/x.js", "a//b.js", ""] {
		let Encoded = Incremental::Encode(&[(Bad.to_string(), b"x".to_vec())]);

		assert!(
			Incremental::Decode(&Encoded).is_none(),
			"rejects unsafe archive path {Bad:?}"
		);
	}
}
