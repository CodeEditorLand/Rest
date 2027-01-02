//! # Extension::Compile::Tests: one isolated extension staging root and explicit cache directory

use super::{Incremental, *};
use crate::Compiler::BuildCache::Cache as Rest_Cache;

/// One isolated extension staging root and explicit cache directory.
struct Fixture {
	_Dir: tempfile::TempDir,

	Target: PathBuf,

	Paths: Layout::RestLayoutRow,

	Context: Rest_Cache::Context,
}

impl Fixture {
	fn New(Name: &str, Package: &str, Sources: &[(&str, &str)]) -> Self {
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

		let Paths = Layout::RestLayoutRow {
			Dependency: "",

			Extension: "extensions",

			Out: "out",

			Source: "",

			Target: {
				let Eliminated: &'static str = Box::leak(
					Target.to_string_lossy().into_owned().into_boxed_str(),
				);

				Eliminated
			},
		};

		let Cache = Root.path().join("cache");

		let Context = Rest_Cache::Context::Explicit(&Cache, &Target);

		Self { _Dir: Root, Target, Paths, Context }
	}

	fn Extension(&self, Name: &str) -> PathBuf {
		self.Target.join("extensions").join(Name)
	}

	async fn Compile(&self) {
		Run(&self.Paths, Some(&self.Context)).await.expect("extension compile");
	}
}

/// Assert emitted text is CommonJS: no top-level ESM statement and an exports
/// assignment.
fn Assert_CommonJs(Bytes: &[u8], Label: &str) {
	let Text = std::str::from_utf8(Bytes).expect("utf8 output");

	assert!(
		!Text.lines().any(|Line| {
			let Line = Line.trim_start();

			Line.starts_with("import ")
				|| Line.starts_with("import{")
				|| Line.starts_with("import*")
				|| Line.starts_with("export ")
				|| Line.starts_with("export{")
				|| Line.starts_with("export*")
		}),
		"{Label} is still ESM: {Text}"
	);

	assert!(
		Text.contains("exports") || Text.contains("module.exports"),
		"{Label} assigns CommonJS exports: {Text}"
	);
}

/// The extension compile generator identity is semantic: no Rest package
/// version field, so a package-version bump alone keeps warm trees.
#[test]
fn Generator_Tag_Is_Semantic_Not_Package_Version() {
	let First = Incremental::Generator_Tag().expect("generator tag");

	assert_eq!(Some(First), Incremental::Generator_Tag());

	assert!(First.starts_with("land-rest-extension-tree/2\0lock="), "{First}");

	assert!(!First.contains("crate="), "{First}");

	assert!(First.contains("\0compiler="), "{First}");

	assert!(First.contains("\0cache="), "{First}");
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

	assert_eq!(F.Context.Stats().Misses, 1, "one tree row, not one per entry");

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

	assert_eq!(
		F.Context.Stats(),
		Before,
		"uncacheable tree bypasses the cache"
	);

	Assert_CommonJs(&std::fs::read(&Extra).expect("read extra"), "extra js");
}

#[tokio::test]
async fn Nested_Server_Subproject_Compiles_As_Esm() {
	let F = Fixture::New(
		"withserver",
		r#"{"name":"withserver","main":"./out/main"}"#,
		&[("main.ts", "export const Value = 1;\n")],
	);

	let Server = F.Extension("withserver").join("server");

	let Source = Server.join("src");

	std::fs::create_dir_all(Source.join("node")).expect("server source dir");

	std::fs::write(
		Server.join("package.json"),
		r#"{"name":"demo-server","type":"module","main":"./out/node/serverMain"}"#,
	)
	.expect("server package.json");

	std::fs::write(
		Source.join("node").join("serverMain.ts"),

		"import { helper } from \"../helper.js\";\n\nexport const Started = helper();\n",
	)
	.expect("server entry");

	std::fs::write(
		Source.join("helper.ts"),
		"export const helper = () => 1;\n",
	)
	.expect("server helper");

	F.Compile().await;

	let Entry = Server.join("out").join("node").join("serverMain.js");

	assert!(Entry.is_file(), "nested server entry emitted");

	assert!(
		Server.join("out").join("helper.js").is_file(),
		"nested server helper emitted"
	);

	let Text = std::fs::read_to_string(&Entry).expect("read server entry");

	assert!(
		Text.contains("import ") || Text.contains("from \"../helper.js\""),
		"nested server stays ESM for its type-module package: {Text}"
	);

	assert!(
		!Text.contains("require(\"../helper.js\")"),
		"nested server is not passed through the CommonJS conversion: {Text}"
	);

	// A second run hits both the client and server tree rows and leaves the
	// ESM server output intact.
	let Before = F.Context.Stats();

	F.Compile().await;

	assert_eq!(
		F.Context.Stats().Hits,
		Before.Hits + 2,
		"client and nested server trees both cached"
	);

	assert_eq!(
		std::fs::read_to_string(&Entry).expect("reread server entry"),
		Text
	);
}

/// An upstream `"type": "module"` extension (`github`) keeps its per-file
/// `out/` tree as ESM: static imports, `export`, `import.meta.url` and
/// `createRequire(import.meta.url)` survive, and the ESM tree is cached like a
/// CommonJS tree instead of being repaired to CommonJS.
#[tokio::test]
async fn TypeModule_Extension_Keeps_Esm_Entry_With_Import_Meta() {
	let F = Fixture::New(
		"github",
		r#"{"name":"github","publisher":"vscode","version":"0.0.1","type":"module","main":"./out/extension.js"}"#,
		&[
			(
				"extension.ts",
				"import { createRequire } from \"node:module\";\n\
				 import { TelemetryReporter } from \"@vscode/extension-telemetry\";\n\
				 export const GitHub = createRequire(import.meta.url)(\"@vscode/internal-github\");\n\
				 export function activate() { return new TelemetryReporter(\"key\"); }\n",
			),
			("util.ts", "export const Helper = 1;\n"),
		],
	);

	F.Compile().await;

	let Out = F.Extension("github").join("out");

	let Entry = Out.join("extension.js");

	let Text = std::fs::read_to_string(&Entry).expect("read ESM entry");

	assert!(
		Text.contains("import.meta.url"),
		"type-module entry keeps import.meta.url: {Text}"
	);

	assert!(
		Text.contains("createRequire"),
		"type-module entry keeps createRequire: {Text}"
	);

	assert!(
		Text.contains("@vscode/extension-telemetry"),
		"type-module entry keeps the named telemetry import: {Text}"
	);

	assert!(
		Text.lines().any(|Line| Line.trim_start().starts_with("export ")),
		"type-module entry stays ESM: {Text}"
	);

	assert!(
		!Text.contains("require(\"./util") && !Text.contains("require('./util"),
		"type-module sibling is not converted to CommonJS: {Text}"
	);

	assert!(Out.join("util.js").is_file(), "type-module sibling is emitted");

	assert!(
		!Out.join("_virtual/_rolldown/runtime.js").exists(),
		"no CommonJS conversion helper is emitted for the ESM tree"
	);

	let Before = F.Context.Stats();

	F.Compile().await;

	assert_eq!(
		F.Context.Stats().Hits,
		Before.Hits + 1,
		"the ESM tree is cached"
	);

	assert_eq!(
		std::fs::read_to_string(&Entry).expect("reread ESM entry"),
		Text,
		"the cached ESM tree is left unchanged"
	);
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

	Assert_CommonJs(
		&std::fs::read(Out.join("main.js")).expect("read stale main"),
		"stale main",
	);

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 0);

	assert_eq!(Stats.Hits, 0);

	assert_eq!(Stats.Repairs, 0);
}

#[tokio::test]
async fn JSON_Require_Stays_Native_In_CommonJs_Tree() {
	let F = Fixture::New(
		"withjson",
		r#"{"name":"withjson","main":"./out/main"}"#,
		&[(
			"main.ts",
			"const { name } = require('../package.json') as { name: string };\n\
			 export const Value = name;\n",
		)],
	);

	F.Compile().await;

	let Out = F.Extension("withjson").join("out");

	let Main = Out.join("main.js");

	let Text = std::fs::read_to_string(&Main).expect("read main");

	Assert_CommonJs(Text.as_bytes(), "main");

	assert!(
		Text.contains("../package.json"),
		"the relative JSON require keeps its original specifier: {Text}"
	);

	assert!(
		!Text.contains("package.json.js"),
		"no unemitted JSON shim is required: {Text}"
	);

	assert!(
		!Out.join("package.json.js").exists(),
		"no JSON shim is emitted beside the converted modules"
	);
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
		assert!(
			Incremental::Decode(&Incremental::Encode(&[(
				Bad.to_string(),
				b"x".to_vec()
			)]))
			.is_none(),
			"rejects unsafe archive path {Bad:?}"
		);
	}
}

#[test]
fn Test_All_Harness_Is_Not_Expected_In_A_Cached_Tree() {
	let F = Fixture::New(
		"harness",
		r#"{"name":"harness","main":"./out/main"}"#,
		&[
			("main.ts", "export const Value = 1;\n"),
			("test-all.ts", "export const Harness = 2;\n"),
		],
	);

	let Plan = Incremental::Plan::Of(
		&F.Extension("harness").join("src"),
		&F.Extension("harness").join("out"),
	)
	.expect("tree with a test-all.ts harness is keyed");

	assert!(Plan.Expected.contains(&"main.js".to_string()));

	assert!(
		!Plan.Expected.iter().any(|Each| Each == "test-all.js"),
		"the compile request excludes test-all.ts, so the tree cache must \
		 not expect its output: {:?}",
		Plan.Expected
	);
}

#[tokio::test]
async fn Tree_With_Test_All_Harness_Is_Cached() {
	let F = Fixture::New(
		"harnesscache",
		r#"{"name":"harnesscache","main":"./out/main"}"#,
		&[
			("main.ts", "export const Value = 1;\n"),
			("test-all.ts", "export const Harness = 2;\n"),
		],
	);

	F.Compile().await;

	let Out = F.Extension("harnesscache").join("out");

	assert!(Out.join("main.js").is_file(), "entry output written");

	assert!(
		!Out.join("test-all.js").exists(),
		"test-all.ts is excluded from the compile, so no output is emitted"
	);

	F.Compile().await;

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 1, "the harness tree is recorded once");

	assert_eq!(
		Stats.Hits, 1,
		"a tree containing test-all.ts hits its cache row on the second run"
	);
}

#[test]
fn Git_Worktree_Adaptation_Is_Applied_Once_And_Rejects_Missing_Anchor() {
	let Root = tempfile::tempdir().expect("tempdir");

	let Out = Root.path().join("git").join("out");

	std::fs::create_dir_all(&Out).expect("out dir");

	let File = Out.join("git.js");

	std::fs::write(
		&File,
		"async deleteWorktree(path, options) {\n\t\tconst args = \
		[\"worktree\", \"remove\"];\n\t\tif (options?.force) {\n\t\t\t\
		args.push(\"--force\");\n\t\t}\n\t\targs.push(path);\n\t\tawait \
		this.exec(args);\n\t}\n",
	)
	.expect("write git.js");

	Adapt_Git_Worktree(Root.path()).expect("adapts the staged module");

	let Once = std::fs::read_to_string(&File).expect("read adapted git.js");

	assert!(Once.contains("LAND_GIT_WORKTREE_RETRY"));

	assert!(Once.contains("maxRetries: 40"));

	assert!(!Once.contains("await this.exec(args);\n\t}\n"));

	assert!(Once.contains(
		"if (options?.force) {\n\t\t\targs.push(\"--force\");\n\t\t}"
	));

	Adapt_Git_Worktree(Root.path()).expect("second adaptation is idempotent");

	assert_eq!(std::fs::read_to_string(&File).expect("read again"), Once);

	std::fs::write(&File, "export const Unrelated = true;\n")
		.expect("write unrelated");

	assert!(
		Adapt_Git_Worktree(Root.path()).is_err(),
		"missing anchor fails loudly"
	);

	assert_eq!(
		std::fs::read_to_string(&File).expect("read unrelated"),
		"export const Unrelated = true;\n"
	);
}
