//! # Test::Build::Extension: compile and stage the upstream extension-host suites
//!
//! ## Contract
//!
//! - `Compiles`: the upstream extension source roots the extension-host test
//!   suites live in and the extension `out/` directories they compile to. The
//!   product extension compile excludes `/test/` (and excludes
//!   `vscode-api-tests` entirely), so the stage owns these outputs:
//!   `vscode-api-tests/src` compiles as one tree (product entry, shared
//!   `memfs`/`utils`, and both test folders) to `vscode-api-tests/out`; the six
//!   other extensions compile their whole test source directory to `out/test`.
//!   `typescript-language-features` compiles `src/test` (not only
//!   `src/test/unit`) so the shared `testUtils.ts` / `suggestTestHelpers.ts` /
//!   test runner `index.ts` helpers land beside `out/test/unit`; its `smoke/`
//!   subtree is skipped because the web integration invocation runs only
//!   `--extensionTestsPath=out/test/unit`.
//! - `Suites`: the eight upstream `scripts/test-web-integration` invocations:
//!   the extension development path, compiled tests path, workspace fixture and
//!   source root of each. `Manifest_Value` emits one row per suite and, per
//!   row, the complete launch contract derived from the same `Suite`
//!   (`Resolve_Workspace_Kind`, `Resolve_Proposed_API_Grants`,
//!   `Compose_Launch_Arguments`, `Compose_Web_Payload_Pairs`):
//!   `launch.arguments` is the exact `Mountain Open` argv with every path
//!   relative to `<Target>`, `launch.proposedApi` the `--EnableProposedAPI`
//!   grants, `launch.workspaceKind` `folder` / `workspace` / `temporary` (a
//!   temporary suite gets a fresh empty folder from the launcher, matching
//!   upstream `mktemp -d`), and `launch.payload` the upstream served-workbench
//!   `payload` pairs. A launcher reads these rows instead of hand-building
//!   flags.
//! - `Carries`: the verbatim `vscode-api-tests` extension manifest, workspace
//!   fixtures and `.code-workspace` file the runner passes to the workbench.
//! - `Runner`: the upstream CommonJS test runner closure (`test/package.json`,
//!   `test/integration/electron/testrunner.js` and its declaration), staged
//!   into `<Target>/test` so every extension `index.js` resolves
//!   `../../../../test/integration/electron/testrunner`.
//! - `Fn(<Target>, <Dependency>, <Out>, <Config>) -> anyhow::Result<Report>`:
//!   when `<Dependency>/extensions` exists, cleans the declared test-only
//!   extension outputs, compiles every `.ts` source below each compile root
//!   with the extension test policy (product dialect, `commonjs` module
//!   spelling and CommonJS TS transform so `export =` is lowered, source maps
//!   on, minify/mangle off, comments on), then converts each output tree to
//!   CommonJS through Rolldown preserved modules (parent-relative imports that
//!   leave the compile root stay external, so product `out/` siblings are
//!   required at runtime and never rewritten or inlined). OXC leaves plain ESM
//!   `import`/`export` syntax after the CommonJS TS transform, so the Rolldown
//!   pass is required; it emits the `_virtual/_rolldown/runtime*.js` helper,
//!   which is recorded as a generated row. Stale OXC maps are removed (the
//!   certified outputs are CommonJS modules, not mapped ESM), Rolldown's
//!   absolute module-path comments are stripped so output bytes do not depend
//!   on the staging path, and every converted `.js` output begins with a `"use
//!   strict";` directive (Rolldown omits it for these modules while upstream
//!   `tsc` emits it; the web extension host evaluates the module body with `new
//!   Function`, so without the directive strict-mode assignments silently
//!   no-op).
//! - Also copies `Carries` and `Runner` verbatim into `<Target>` and returns
//!   the typed `Report` (`Modules`, `Fixtures`, `Runner`, `Cached`,
//!   `Converted`). An absent `<Dependency>/extensions` directory returns the
//!   empty report (synthetic unit-only trees keep their existing stage).
//! - `Manifest_Value(<Report>, <Unavailable>) -> serde_json::Value`: the
//!   additive `extensions` block of `vs/land-test/manifest.json`: suites, test
//!   rows with `module`, `suite`, `extension`, `source`, `output`, `provenance`
//!   (`sourceSHA256`, `outputSHA256`, `map:false`), `runtime.available/reason`,
//!   helper rows, generated helper rows, carried fixture rows, runner rows, the
//!   `nodePath` runner expectation and summary counts. Every suite row also
//!   carries its `launch` contract (`arguments`, `payload`, `proposedApi`,
//!   `workspaceKind`) so the packaged or served variant launches the suite with
//!   the stock workbench test runner. A missing runner package marks every test
//!   row unavailable; a missing per-module test-only package marks that module
//!   unavailable.
//! - `MUST` write only below `<Target>`: extension outputs, the test-only
//!   `vscode-api-tests` tree, `<Target>/test/**`; product extension `out/`
//!   modules and product `node_modules` are never touched.
//! - `MUST NOT` run without `TestStage`: this module is declared only below
//!   `Test::Build`, which is compiled only with the off-by-default `TestStage`
//!   feature and called only from `Test::Build::Run::Fn_With`.
//!
//! ## Limits
//!
//! - Compiles and stages only; execution belongs to the upstream
//!   `test/integration/browser` payload and the extension host: the launcher
//!   starts the packaged or served workbench with the suite's `launch`
//!   arguments/payload, the stock workbench `_handleExtensionTests` calls
//!   `$extensionTestsExecute` on the extension host and exits through
//!   `nativeHost:exit` with the runner's exit code. The runner must expose
//!   `<Target>/test-runtime/node_modules` to Node's CommonJS resolution
//!   (`NODE_PATH`, recorded as `runner.nodePath`) because extension test
//!   modules and `test/integration/electron/testrunner.js` do not sit below a
//!   merged test fixture root.
//! - The extension test output is CommonJS only; no per-module source map is
//!   claimed for the converted modules (`map:false`).
//! - `@vscode/internal-github`, `node-forge` and `straightforward` are not in
//!   the workspace pnpm store today; `Test::Stage::Runtime` reports the
//!   affected modules unavailable in the manifest instead of installing them.
//! - Records one `Rest.Test.Extension` `Hosted::Stage` row around the bounded
//!   worker batch and one `Rest.Asset.Carry` row around the verbatim fixture
//!   and runner copy, exposing wall, CPU and peak working set for the Compiler
//!   and Asset workloads; telemetry is best-effort observation and never
//!   changes the emitted modules, fixtures or returned errors.

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use rayon::prelude::*;

use crate::{Compiler, Configuration};

/// One upstream extension test compile root.
#[derive(Clone, Copy)]
pub struct Compile {
	/// Stable identifier used by `Suite.Compile`.
	pub ID: &'static str,

	/// Extension directory name below `<Dependency>/extensions`.
	pub Extension: &'static str,

	/// Source directory relative to `<Dependency>`.
	pub Source: &'static str,

	/// Output directory relative to `<Target>`.
	pub Output: &'static str,

	/// Parent-relative import patterns that leave this compile root and must
	/// stay external (product `out/` siblings or the staged test runner).
	pub Escape: &'static [&'static str],

	/// Relative source prefixes below `Source` to leave out of this compile
	/// root (for example the TypeScript extension's desktop `smoke/` suite).
	pub Skip: &'static [&'static str],
}

/// The upstream extension test compile roots.
pub const Compiles: &[Compile] = &[
	Compile {
		Escape: &["../../*"],

		Extension: "vscode-api-tests",

		ID: "vscode-api-tests",

		Output: "extensions/vscode-api-tests/out",

		Source: "extensions/vscode-api-tests/src",

		Skip: &[],
	},
	Compile {
		Escape: &["../*"],

		Extension: "typescript-language-features",

		ID: "typescript-language-features",

		Output: "extensions/typescript-language-features/out/test",

		Source: "extensions/typescript-language-features/src/test",

		// The shared helpers (`testUtils.ts`, `suggestTestHelpers.ts`) and the
		// legacy runner `index.ts` live at `src/test`, one level above the unit
		// suite. Only the web integration suite's `unit/` folder is runnable;
		// the desktop `smoke/` tests are not part of the eight suites.
		Skip: &["smoke/"],
	},
	Compile {
		Escape: &["../*"],

		Extension: "markdown-language-features",

		ID: "markdown-language-features",

		Output: "extensions/markdown-language-features/out/test",

		Source: "extensions/markdown-language-features/src/test",

		Skip: &[],
	},
	Compile {
		Escape: &["../*"],

		Extension: "emmet",

		ID: "emmet",

		Output: "extensions/emmet/out/test",

		Source: "extensions/emmet/src/test",

		Skip: &[],
	},
	Compile {
		Escape: &["../*"],

		Extension: "git",

		ID: "git",

		Output: "extensions/git/out/test",

		Source: "extensions/git/src/test",

		Skip: &[],
	},
	Compile {
		Escape: &["../*"],

		Extension: "ipynb",

		ID: "ipynb",

		Output: "extensions/ipynb/out/test",

		Source: "extensions/ipynb/src/test",

		Skip: &[],
	},
	Compile {
		Escape: &["../*"],

		Extension: "configuration-editing",

		ID: "configuration-editing",

		Output: "extensions/configuration-editing/out/test",

		Source: "extensions/configuration-editing/src/test",

		Skip: &[],
	},
];

/// One upstream extension-host test suite invocation.
#[derive(Clone, Copy)]
pub struct Suite {
	/// Stable suite id (`<extension>` or `<extension>/<folder>`).
	pub ID: &'static str,

	/// Extension directory name.
	pub Extension: &'static str,

	/// Compile root id this suite's tests are emitted under.
	pub Compile: &'static str,

	/// Folder below the compile output root that holds the tests, or empty for
	/// the whole compile root.
	pub Test_Prefix: &'static str,

	/// `--extensionDevelopmentPath` relative to `<Target>`.
	pub Development_Path: &'static str,

	/// `--extensionTestsPath` relative to `<Target>`.
	pub Tests_Path: &'static str,

	/// `--workspacePath` fixture relative to `<Target>`, or `None` for a
	/// temporary empty workspace created by the runner.
	pub Workspace: Option<&'static str>,
}

/// The eight upstream `test-web-integration` extension-host suites.
pub const Suites: &[Suite] = &[
	Suite {
		Compile: "vscode-api-tests",

		Development_Path: "extensions/vscode-api-tests",

		Extension: "vscode-api-tests",

		ID: "vscode-api-tests/singlefolder-tests",

		Test_Prefix: "singlefolder-tests",

		Tests_Path: "extensions/vscode-api-tests/out/singlefolder-tests",

		Workspace: Some("extensions/vscode-api-tests/testWorkspace"),
	},
	Suite {
		Compile: "vscode-api-tests",

		Development_Path: "extensions/vscode-api-tests",

		Extension: "vscode-api-tests",

		ID: "vscode-api-tests/workspace-tests",

		Test_Prefix: "workspace-tests",

		Tests_Path: "extensions/vscode-api-tests/out/workspace-tests",

		Workspace: Some(
			"extensions/vscode-api-tests/testworkspace.code-workspace",
		),
	},
	Suite {
		Compile: "typescript-language-features",

		Development_Path: "extensions/typescript-language-features",

		Extension: "typescript-language-features",

		ID: "typescript-language-features",

		Test_Prefix: "unit",

		Tests_Path: "extensions/typescript-language-features/out/test/unit",

		Workspace: Some(
			"extensions/typescript-language-features/test-workspace",
		),
	},
	Suite {
		Compile: "markdown-language-features",

		Development_Path: "extensions/markdown-language-features",

		Extension: "markdown-language-features",

		ID: "markdown-language-features",

		Test_Prefix: "",

		Tests_Path: "extensions/markdown-language-features/out/test",

		Workspace: Some("extensions/markdown-language-features/test-workspace"),
	},
	Suite {
		Compile: "emmet",

		Development_Path: "extensions/emmet",

		Extension: "emmet",

		ID: "emmet",

		Test_Prefix: "",

		Tests_Path: "extensions/emmet/out/test",

		Workspace: Some("extensions/emmet/test-workspace"),
	},
	Suite {
		Compile: "git",

		Development_Path: "extensions/git",

		Extension: "git",

		ID: "git",

		Test_Prefix: "",

		Tests_Path: "extensions/git/out/test",

		Workspace: None,
	},
	Suite {
		Compile: "ipynb",

		Development_Path: "extensions/ipynb",

		Extension: "ipynb",

		ID: "ipynb",

		Test_Prefix: "",

		Tests_Path: "extensions/ipynb/out/test",

		Workspace: None,
	},
	Suite {
		Compile: "configuration-editing",

		Development_Path: "extensions/configuration-editing",

		Extension: "configuration-editing",

		ID: "configuration-editing",

		Test_Prefix: "",

		Tests_Path: "extensions/configuration-editing/out/test",

		Workspace: None,
	},
];

/// The workspace a suite opens, derived from its upstream fixture: `folder`
/// for a plain directory, `workspace` for a `.code-workspace` file and
/// `temporary` when the upstream script opens a fresh `mktemp -d` folder.
pub fn Resolve_Workspace_Kind(Suite: &Suite) -> &'static str {
	match Suite.Workspace {
		Some(Path) if Path.ends_with(".code-workspace") => "workspace",

		Some(_) => "folder",

		None => "temporary",
	}
}

/// The proposed-API extension identifiers the upstream script grants to a
/// suite: only the two `vscode-api-tests` invocations pass
/// `--enable-proposed-api=vscode.vscode-api-tests`.
pub fn Resolve_Proposed_API_Grants(Suite: &Suite) -> &'static [&'static str] {
	if Suite.Extension == "vscode-api-tests" {
		&["vscode.vscode-api-tests"]
	} else {
		&[]
	}
}

/// The exact `Mountain Open` arguments for one suite. Every path is relative
/// to `<Target>` (the staging root that owns `extensions/`), and a
/// `temporary` workspace is left for the launcher to supply as `--Folder`.
pub fn Compose_Launch_Arguments(Suite: &Suite) -> Vec<String> {
	let mut Arguments = vec![String::from("Open")];

	Arguments.push(String::from("--extensionDevelopmentPath"));

	Arguments.push(Suite.Development_Path.to_string());

	Arguments.push(String::from("--ExtensionTestsPath"));

	Arguments.push(Suite.Tests_Path.to_string());

	if let Some(Workspace) = Suite.Workspace {
		Arguments.push(String::from(match Resolve_Workspace_Kind(Suite) {
			"workspace" => "--Workspace",

			_ => "--Folder",
		}));

		Arguments.push(Workspace.to_string());
	}

	for Grant in Resolve_Proposed_API_Grants(Suite) {
		Arguments.push(String::from("--EnableProposedAPI"));

		Arguments.push((*Grant).to_string());
	}

	Arguments
}

/// The upstream `test/integration/browser` `payload` pairs for one suite, in
/// upstream order (paths relative to `<Target>`; the served-workbench launcher
/// resolves them to resource URIs on the server authority).
pub fn Compose_Web_Payload_Pairs(Suite: &Suite) -> Vec<Vec<String>> {
	vec![
		vec![
			String::from("extensionDevelopmentPath"),
			Suite.Development_Path.to_string(),
		],
		vec![String::from("extensionTestsPath"), Suite.Tests_Path.to_string()],
		vec![String::from("enableProposedApi"), String::new()],
		vec![String::from("skipWelcome"), String::from("true")],
	]
}

/// One verbatim extension fixture copied from `<Dependency>` to `<Target>`.
#[derive(Clone, Copy)]
pub struct Carry {
	/// Path relative to `<Dependency>` and to `<Target>`.
	pub Source: &'static str,

	/// Copy the whole directory recursively when true.
	pub Directory: bool,
}

/// The verbatim `vscode-api-tests` extension tree pieces the suites need.
pub const Carries: &[Carry] = &[
	Carry {
		Directory: false,

		Source: "extensions/vscode-api-tests/package.json",
	},
	Carry {
		Directory: false,

		Source: "extensions/vscode-api-tests/testworkspace.code-workspace",
	},
	Carry {
		Directory: true,

		Source: "extensions/vscode-api-tests/testWorkspace",
	},
	Carry {
		Directory: true,

		Source: "extensions/vscode-api-tests/testWorkspace2",
	},
];

/// The upstream extension test runner closure, relative to `<Dependency>`.
pub const Runner: &[&str] = &[
	"test/integration/electron/testrunner.d.ts",
	"test/integration/electron/testrunner.js",
	"test/package.json",
];

/// Version of the extension test compile policy.
pub const Policy_Version: &str = "land-test-extension-compile-policy/1";

/// One planned upstream extension source file.
struct Plan_Entry {
	Path: PathBuf,

	Extension: String,

	Source: String,

	Output: String,

	Test: bool,

	Suite: Option<String>,

	Source_SHA256: String,

	Source_Bytes: u64,
}

/// One compiled, helper or generated extension test output.
pub struct Module_Row {
	pub Module: Option<String>,

	pub Kind: &'static str,

	pub Suite: Option<String>,

	pub Extension: String,

	pub Source: String,

	pub Output: String,

	pub Source_SHA256: String,

	pub Source_Bytes: u64,

	pub Output_SHA256: String,

	pub Output_Bytes: u64,

	pub Format: &'static str,
}

/// One verbatim copied extension fixture or runner file.
pub struct File_Row {
	pub Path: String,

	pub SHA256: String,

	pub Bytes: u64,
}

/// What one extension test staging pass produced.
pub struct Report {
	pub Modules: Vec<Module_Row>,

	pub Fixtures: Vec<File_Row>,

	pub Runner: Vec<File_Row>,

	pub Cached: usize,

	pub Converted: usize,
}

impl Report {
	/// The empty report for an upstream tree without an `extensions/` root.
	pub fn Empty() -> Self {
		Self {
			Cached: 0,

			Converted: 0,

			Fixtures: Vec::new(),

			Modules: Vec::new(),

			Runner: Vec::new(),
		}
	}

	pub fn Tests(&self) -> usize {
		self.Modules.iter().filter(|Each| Each.Kind == "test").count()
	}

	pub fn Helpers(&self) -> usize {
		self.Modules.iter().filter(|Each| Each.Kind == "helper").count()
	}

	pub fn Generated(&self) -> usize {
		self.Modules.iter().filter(|Each| Each.Kind == "generated").count()
	}

	pub fn Compiled(&self) -> usize { self.Tests() + self.Helpers() }

	pub fn Is_Empty(&self) -> bool {
		self.Modules.is_empty()
			&& self.Fixtures.is_empty()
			&& self.Runner.is_empty()
	}
}

/// The compile root with the given id.
fn Compile_Of(ID: &str) -> Option<&'static Compile> {
	Compiles.iter().find(|Each| Each.ID == ID)
}

/// The suite a source belongs to, when it belongs to one.
///
/// A suite owns the tests and helpers below its `Test_Prefix` (the whole
/// compile root when empty). Shared helpers above a suite folder, such as
/// `vscode-api-tests`'s `extension.ts`/`memfs.ts`/`utils.ts` and
/// `typescript-language-features`'s `testUtils.ts`/`suggestTestHelpers.ts`/
/// `index.ts`, stay suite-less.
fn Suite_Of(Compile_ID: &str, Relative: &str) -> Option<&'static str> {
	for Each in Suites {
		if Each.Compile != Compile_ID {
			continue;
		}

		if Each.Test_Prefix.is_empty()
			|| Relative.starts_with(&format!("{}/", Each.Test_Prefix))
		{
			return Some(Each.ID);
		}
	}

	None
}

/// Derive the extension test compile policy from the product config.
pub fn Config(
	Config: &Configuration::Request::Compiler::RequestCompilerRow,
) -> Configuration::Request::Compiler::RequestCompilerRow {
	let mut Out = super::Config::Fn(Config);

	// Upstream extension tsconfigs compile with `module: commonjs`; the
	// TypeScript transform must see CommonJS so `export =` is lowered.
	Out.Module = "commonjs".to_string();

	Out.ModuleFormat =
		Configuration::ModuleFormat::ConfigurationModuleFormat::CommonJS;

	Out
}

/// Content digest of the extension test compile policy.
pub fn Fingerprint(
	Config: &Configuration::Request::Compiler::RequestCompilerRow,
) -> String {
	let Extension_Config = super::Config::Fn(Config);

	let Base = super::Config::Fingerprint(&Extension_Config);

	Hosted::Digest::Bytes::Fn(format!("{Policy_Version}\n{Base}\n").as_bytes())
}

/// Compile and stage the upstream extension-host test suites into `<Target>`.
pub fn Fn(
	Target: &str,

	Dependency: &str,

	Out: &str,

	Config: &Configuration::Request::Compiler::RequestCompilerRow,
) -> anyhow::Result<Report> {
	let Upstream = Path::new(Dependency);

	if !Upstream.join("extensions").is_dir() {
		return Ok(Report::Empty());
	}

	let Plan = Plan(Dependency)?;

	let Extension_Config = super::Config::Fn(Config);

	let Config_Digest = Fingerprint(Config);

	let Compiler = Compiler::RestCompiler::Fn(Extension_Config.clone());

	let Pool = Hosted::Execution::Rayon::Build_Named(
		super::Jobs::Fn(),
		Hosted::Execution::Topology::RAYON_STACK_BYTES,
		"land-test-extension",
	)
	.map_err(|Cause| {
		anyhow::anyhow!("test extension: cannot build worker pool: {Cause}")
	})?;

	Clean(Target)?;

	let Target_Owned = Target.to_string();

	let Out_Owned = Out.to_string();

	let (Batch, Measured) = Hosted::Stage::Measure(
		|| -> Result<Vec<Result<bool, String>>, String> {
			Ok(Pool.install(|| {
				Plan.par_iter()
					.map(|Each| -> Result<bool, String> {
						let Source_Path = Each.Path.clone();

						let Text = Source_Path.to_string_lossy().into_owned();

						let Destination =
							Path::new(&Target_Owned).join(&Each.Output);

						if let Some(Parent) = Destination.parent() {
							std::fs::create_dir_all(Parent).map_err(
								|Cause| {
									format!(
										"test extension compile: cannot create {}: \
							 {Cause}",
										Parent.display()
									)
								},
							)?;
						}

						let Source = std::fs::read_to_string(&Source_Path)
							.map_err(|Cause| {
								format!(
									"test extension compile: cannot read {}: {Cause}",
									Source_Path.display()
								)
							})?;

						let Key = super::Cache::Key(
							&Config_Digest,
							&Each.Source,
							Source.as_bytes(),
						);

						let Cached =
							super::Cache::Load(&Out_Owned, &Key, &Destination)
								.map_err(|Cause| {
									format!(
										"test extension compile: cache {}: {Cause}",
										Each.Source
									)
								})?;

						if !Cached {
							Compiler
								.Compile(&Text, Source, &Destination)
								.map_err(|Cause| {
									format!(
										"test extension compile: {}: {Cause}",
										Source_Path.display()
									)
								})?;

							super::Cache::Store(&Out_Owned, &Key, &Destination)
								.map_err(|Cause| {
									format!(
										"test extension compile: cache store {}: \
								 {Cause}",
										Each.Source
									)
								})?;
						}

						Ok(Cached)
					})
					.collect()
			}))
		},
	);

	let Results = match Batch {
		Ok(Results) => {
			let Failed_Count =
				Results.iter().filter(|Each| Each.is_err()).count();

			let Compiled_Count = Results
				.iter()
				.filter(|Each| matches!(*Each, Ok(false)))
				.count();

			let Detail = Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Changed(Compiled_Count > 0)
			.With_Success(Failed_Count == 0);

			let _ = Hosted::Stage::Emit(Hosted::Stage::Record::From(
				"Rest.Test.Extension",
				"Element/Rest/Configuration/Source/Test/Build/Extension.rs",
				Measured,
				Detail,
			));

			Results
		},

		Err(Cause) => {
			let Detail = Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Success(false);

			let _ = Hosted::Stage::Emit(Hosted::Stage::Record::From(
				"Rest.Test.Extension",
				"Element/Rest/Configuration/Source/Test/Build/Extension.rs",
				Measured,
				Detail,
			));

			return Err(anyhow::anyhow!("{Cause}"));
		},
	};

	let mut Failed: Vec<String> = Vec::new();

	let mut Cached = 0usize;

	for Each in Results {
		match Each {
			Ok(Hit) => {
				if Hit {
					Cached += 1;
				}
			},

			Err(Cause) => Failed.push(Cause),
		}
	}

	if !Failed.is_empty() {
		return Err(anyhow::anyhow!(
			"test extension compile: {} file(s) failed:\n{}",
			Failed.len(),
			Failed.join("\n")
		));
	}

	let (Carried, Measured) =
		Hosted::Stage::Measure(|| Carry(Upstream, Path::new(Target)));

	let Detail = match &Carried {
		Ok((Fixtures, Runner_Rows)) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Changed(!Fixtures.is_empty() || !Runner_Rows.is_empty())
		},

		Err(_) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Success(false)
		},
	};

	let _ = Hosted::Stage::Emit(Hosted::Stage::Record::From(
		"Rest.Asset.Carry",
		"Element/Rest/Configuration/Source/Test/Build/Extension.rs",
		Measured,
		Detail,
	));

	let (Fixtures, Runner_Rows) = Carried?;

	let mut Converted = 0usize;

	for Each in Compiles {
		let Out_Root = Path::new(Target).join(Each.Output);

		let (_Count, Did) = Convert_Tree(&Out_Root, Each.Escape)?;

		if Did {
			Converted += 1;
		}
	}

	for Each in Compiles {
		Remove_Maps(&Path::new(Target).join(Each.Output))?;
	}

	let Planned_Outputs: BBTreeSet<String> =
		Plan.iter().map(|Each| Each.Output.clone()).collect();

	let mut Modules: Vec<Module_Row> = Vec::new();

	for Each in &Plan {
		let Output_Path = Path::new(Target).join(&Each.Output);

		let (Output_SHA256, Output_Bytes) =
			Hosted::Digest::Stream::Read(&Output_Path).map_err(|Cause| {
				anyhow::anyhow!(
					"test extension: compiled output missing at {}: {Cause}",
					Output_Path.display()
				)
			})?;

		Modules.push(Module_Row {
			Extension: Each.Extension.clone(),

			Format: "commonjs",

			Kind: match Each.Test {
				true => "test",

				false => "helper",
			},

			Module: match Each.Test {
				true => Some(Each.Output.trim_end_matches(".js").to_string()),

				false => None,
			},

			Output: Each.Output.clone(),

			Output_Bytes,

			Output_SHA256,

			Source: Each.Source.clone(),

			Source_Bytes: Each.Source_Bytes,

			Source_SHA256: Each.Source_SHA256.clone(),

			Suite: Each.Suite.clone(),
		});
	}

	for Each in Compiles {
		let Out_Root = Path::new(Target).join(Each.Output);

		let mut Generated: Vec<PathBuf> = Vec::new();

		Collect_Js(&Out_Root, &mut Generated)?;

		Generated.sort();

		for File in Generated {
			let Relative = File
				.strip_prefix(Path::new(Target))
				.map_err(|Cause| {
					anyhow::anyhow!(
						"test extension: generated output outside target: \
						 {Cause}"
					)
				})?
				.to_string_lossy()
				.replace('\\', "/");

			if Planned_Outputs.contains(&Relative) {
				continue;
			}

			let (SHA256, Bytes) =
				Hosted::Digest::Stream::Read(&File).map_err(|Cause| {
					anyhow::anyhow!(
						"test extension: cannot read generated {}: {Cause}",
						File.display()
					)
				})?;

			Modules.push(Module_Row {
				Extension: Each.Extension.to_string(),

				Format: "generated",

				Kind: "generated",

				Module: None,

				Output: Relative,

				Output_Bytes: Bytes,

				Output_SHA256: SHA256,

				Source: String::new(),

				Source_Bytes: 0,

				Source_SHA256: String::new(),

				Suite: None,
			});
		}
	}

	Modules.sort_by(|A, B| A.Output.cmp(&B.Output));

	Ok(Report { Cached, Converted, Fixtures, Modules, Runner: Runner_Rows })
}

/// Discover and hash every `.ts` source below the compile roots.
fn Plan(Dependency: &str) -> anyhow::Result<Vec<Plan_Entry>> {
	let Upstream = Path::new(Dependency);

	let mut Entries: Vec<Plan_Entry> = Vec::new();

	for Each in Compiles {
		let Input = Upstream.join(Each.Source);

		if !Input.is_dir() {
			return Err(anyhow::anyhow!(
				"test extension: source root `{}` does not exist at {}",
				Each.Source,
				Input.display()
			));
		}

		for Walked in walkdir::WalkDir::new(&Input).sort_by_file_name() {
			let Walked = Walked.map_err(|Cause| {
				anyhow::anyhow!(
					"test extension: cannot walk {}: {Cause}",
					Input.display()
				)
			})?;

			if !Walked.file_type().is_file() {
				continue;
			}

			let Path = Walked.path();

			let Name = Path
				.file_name()
				.map(|Each| Each.to_string_lossy().into_owned())
				.unwrap_or_default();

			if !Name.ends_with(".ts")
				|| Name.ends_with(".d.ts")
				|| Name.ends_with(".d.mts")
				|| Name.ends_with(".d.cts")
			{
				continue;
			}

			let Relative = Path
				.strip_prefix(&Input)
				.map_err(|Cause| {
					anyhow::anyhow!(
						"test extension: source escapes root: {Cause}"
					)
				})?
				.to_string_lossy()
				.replace('\\', "/");

			if Each.Skip.iter().any(|Prefix| Relative.starts_with(*Prefix)) {
				continue;
			}

			let Some(Output_Relative) = Output_Relative(&Relative) else {
				return Err(anyhow::anyhow!(
					"test extension: unsupported source extension {Relative}"
				));
			};

			let Source = format!("{}/{}", Each.Source, Relative);

			let Output = format!("{}/{}", Each.Output, Output_Relative);

			let Test = Name.ends_with(".test.ts");

			let Suite = Suite_Of(Each.ID, &Relative).map(str::to_string);

			let (Source_SHA256, Source_Bytes) =
				Hosted::Digest::Stream::Read(Path).map_err(|Cause| {
					anyhow::anyhow!(
						"test extension: cannot read {}: {Cause}",
						Path.display()
					)
				})?;

			Entries.push(Plan_Entry {
				Extension: Each.Extension.to_string(),

				Output,

				Path: Path.to_path_buf(),

				Source,

				Source_Bytes,

				Source_SHA256,

				Suite,

				Test,
			});
		}
	}

	Entries.sort_by(|A, B| A.Source.cmp(&B.Source));

	Ok(Entries)
}

/// The output path relative to a compile output root.
fn Output_Relative(Relative: &str) -> Option<String> {
	let Compiled =
		match Path::new(Relative).extension().and_then(|Each| Each.to_str())? {
			"ts" | "tsx" => "js",

			"mts" => "mjs",

			"cts" => "cjs",

			_ => {
				return None;
			},
		};

	Some(
		Path::new(Relative)
			.with_extension(Compiled)
			.to_string_lossy()
			.replace('\\', "/"),
	)
}

/// Remove the declared stale test-only extension outputs and runner files.
fn Clean(Target: &str) -> anyhow::Result<()> {
	let Target_Path = Path::new(Target);

	let API = Target_Path.join("extensions/vscode-api-tests");

	if API.is_dir() {
		std::fs::remove_dir_all(&API).map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot remove stale {}: {Cause}",
				API.display()
			)
		})?;
	}

	for Each in Compiles {
		let Output = Target_Path.join(Each.Output);

		if Output.is_dir() {
			std::fs::remove_dir_all(&Output).map_err(|Cause| {
				anyhow::anyhow!(
					"test extension: cannot remove stale {}: {Cause}",
					Output.display()
				)
			})?;
		}
	}

	for Name in Runner {
		let At = Target_Path.join(Name);

		if At.is_file() {
			std::fs::remove_file(&At).map_err(|Cause| {
				anyhow::anyhow!(
					"test extension: cannot remove stale {}: {Cause}",
					At.display()
				)
			})?;
		}
	}

	Ok(())
}

/// Copy one file verbatim and return its content row.
fn Copy_One(
	Dependency: &Path,

	Target: &Path,

	Relative: &str,
) -> anyhow::Result<File_Row> {
	let From = Dependency.join(Relative);

	let To = Target.join(Relative);

	let (SHA256, Bytes) =
		Hosted::Digest::Stream::Read(&From).map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot read {}: {Cause}",
				From.display()
			)
		})?;

	if let Some(Parent) = To.parent() {
		std::fs::create_dir_all(Parent).map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot create {}: {Cause}",
				Parent.display()
			)
		})?;
	}

	Hosted::File::CopyChanged::Fn(&From, &To).map_err(|Why| {
		anyhow::anyhow!(
			"test extension: cannot copy {} -> {}: {Why}",
			From.display(),
			To.display()
		)
	})?;

	Ok(File_Row { Bytes, Path: Relative.to_string(), SHA256 })
}

/// Copy the `vscode-api-tests` fixtures and the runner closure verbatim.
fn Carry(
	Dependency: &Path,

	Target: &Path,
) -> anyhow::Result<(Vec<File_Row>, Vec<File_Row>)> {
	let mut Fixtures: Vec<File_Row> = Vec::new();

	for Each in Carries {
		let From = Dependency.join(Each.Source);

		if Each.Directory {
			if !From.is_dir() {
				return Err(anyhow::anyhow!(
					"test extension: fixture directory missing at {}",
					From.display()
				));
			}

			for Walked in walkdir::WalkDir::new(&From).sort_by_file_name() {
				let Walked = Walked.map_err(|Cause| {
					anyhow::anyhow!(
						"test extension: cannot walk {}: {Cause}",
						From.display()
					)
				})?;

				if !Walked.file_type().is_file() {
					continue;
				}

				let Relative = Walked
					.path()
					.strip_prefix(Dependency)
					.map_err(|Cause| {
						anyhow::anyhow!(
							"test extension: fixture escapes root: {Cause}"
						)
					})?
					.to_string_lossy()
					.replace('\\', "/");

				Fixtures.push(Copy_One(Dependency, Target, &Relative)?);
			}
		} else {
			if !From.is_file() {
				return Err(anyhow::anyhow!(
					"test extension: fixture file missing at {}",
					From.display()
				));
			}

			Fixtures.push(Copy_One(Dependency, Target, Each.Source)?);
		}
	}

	Fixtures.sort_by(|A, B| A.Path.cmp(&B.Path));

	let mut Runner_Rows: Vec<File_Row> = Vec::new();

	for Name in Runner {
		let From = Dependency.join(Name);

		if !From.is_file() {
			return Err(anyhow::anyhow!(
				"test extension: runner file missing at {}",
				From.display()
			));
		}

		Runner_Rows.push(Copy_One(Dependency, Target, Name)?);
	}

	Runner_Rows.sort_by(|A, B| A.Path.cmp(&B.Path));

	Ok((Fixtures, Runner_Rows))
}

/// Collect every `.js` file below `Directory`, skipping `node_modules`.
fn Collect_Js(
	Directory: &Path,

	Files: &mut Vec<PathBuf>,
) -> anyhow::Result<()> {
	if !Directory.is_dir() {
		return Ok(());
	}

	for Entry in std::fs::read_dir(Directory).map_err(|Cause| {
		anyhow::anyhow!(
			"test extension: cannot read {}: {Cause}",
			Directory.display()
		)
	})? {
		let Path = Entry
			.map_err(|Cause| {
				anyhow::anyhow!(
					"test extension: cannot read entry in {}: {Cause}",
					Directory.display()
				)
			})?
			.path();

		if Path.is_dir() {
			if Path.file_name().and_then(|Each| Each.to_str())
				== Some("node_modules")
			{
				continue;
			}

			Collect_Js(&Path, Files)?;
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("js")
		{
			Files.push(Path);
		}
	}

	Ok(())
}

/// Copy every `.js` file from `Directory` below `Root` to `Destination`.
fn Copy_Js(
	Root: &Path,

	Directory: &Path,

	Destination: &Path,
) -> anyhow::Result<usize> {
	let mut Count = 0usize;

	for Entry in std::fs::read_dir(Directory).map_err(|Cause| {
		anyhow::anyhow!(
			"test extension: cannot read {}: {Cause}",
			Directory.display()
		)
	})? {
		let Path = Entry
			.map_err(|Cause| {
				anyhow::anyhow!(
					"test extension: cannot read entry in {}: {Cause}",
					Directory.display()
				)
			})?
			.path();

		if Path.is_dir() {
			Count += Copy_Js(Root, &Path, Destination)?;
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("js")
		{
			let Target =
				Destination.join(Path.strip_prefix(Root).map_err(|Cause| {
					anyhow::anyhow!(
						"test extension: relative path {}: {Cause}",
						Path.display()
					)
				})?);

			if let Some(Parent) = Target.parent() {
				std::fs::create_dir_all(Parent).map_err(|Cause| {
					anyhow::anyhow!(
						"test extension: cannot create {}: {Cause}",
						Parent.display()
					)
				})?;
			}

			Hosted::File::CopyChanged::Fn(&Path, &Target).map_err(|Why| {
				anyhow::anyhow!(
					"test extension: cannot copy {} -> {}: {Why}",
					Path.display(),
					Target.display()
				)
			})?;

			Count += 1;
		}
	}

	Ok(Count)
}

/// Whether `Text` still carries static ESM syntax.
///
/// The text is parsed as an ES module and only real AST `import`/`export`
/// declarations and `import.meta` count. Words inside comments, strings,
/// template literals (the API `module.test.ts` embeds an ESM `.mjs` fixture
/// template) and ordinary identifiers are ignored, and dynamic `import(...)`
/// is valid CommonJS. A malformed text falls back to the conservative line
/// scan so a broken conversion is still refused.
pub fn Has_Esm_Syntax(Text: &str) -> bool {
	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed: Syntactic::TypeScript::Oxc::Parser::ParserReturn =
		Syntactic::TypeScript::Parse::Fn::Fn(
			&Allocator,
			Text,
			Syntactic::TypeScript::Oxc::SourceType::mjs(),
		);

	if !Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed).is_empty()
		|| Parsed.fatal_error
	{
		return Esm_Heuristic(Text);
	}

	let mut Detector = Esm_Detector { Found: false };

	Syntactic::TypeScript::Traverse::Fn(&Parsed.program, &mut Detector);

	Detector.Found
}

/// The pre-AST line scan kept only as a malformed-input fallback.
fn Esm_Heuristic(Text: &str) -> bool {
	for Line in Text.lines() {
		let Line = Line.trim_start_matches('\u{feff}').trim_start();

		if Line.starts_with("import ")
			|| Line.starts_with("import{")
			|| Line.starts_with("import*")
			|| Line.starts_with("import.meta")
			|| Line.starts_with("export ")
			|| Line.starts_with("export{")
			|| Line.starts_with("export*")
		{
			return true;
		}
	}

	false
}

/// Collects whether any ESM-only node was visited.
struct Esm_Detector {
	Found: bool,
}

impl<'a> Syntactic::TypeScript::Traverse::Visit<'a> for Esm_Detector {
	fn visit_import_declaration(
		&mut self,

		_It: &Syntactic::TypeScript::Oxc::Ast::ast::ImportDeclaration<'a>,
	) {
		self.Found = true;
	}

	fn visit_export_declaration(
		&mut self,

		_It: &Syntactic::TypeScript::Oxc::Ast::ast::ExportDeclaration<'a>,
	) {
		self.Found = true;
	}

	fn visit_export_named_declaration(
		&mut self,

		_It: &Syntactic::TypeScript::Oxc::Ast::ast::ExportNamedDeclaration<'a>,
	) {
		self.Found = true;
	}

	fn visit_export_from_declaration(
		&mut self,

		_It: &Syntactic::TypeScript::Oxc::Ast::ast::ExportFromDeclaration<'a>,
	) {
		self.Found = true;
	}

	fn visit_export_default_declaration(
		&mut self,

		_It: &Syntactic::TypeScript::Oxc::Ast::ast::ExportDefaultDeclaration<
			'a,
		>,
	) {
		self.Found = true;
	}

	fn visit_export_all_declaration(
		&mut self,

		_It: &Syntactic::TypeScript::Oxc::Ast::ast::ExportAllDeclaration<'a>,
	) {
		self.Found = true;
	}

	fn visit_import_meta(
		&mut self,

		_It: &Syntactic::TypeScript::Oxc::Ast::ast::ImportMeta,
	) {
		self.Found = true;
	}
}

/// Convert one compiled extension test output tree to CommonJS.
fn Convert_Tree(Out: &Path, Escape: &[&str]) -> anyhow::Result<(usize, bool)> {
	if !Out.is_dir() {
		return Ok((0, false));
	}

	let mut Files: Vec<PathBuf> = Vec::new();

	Collect_Js(Out, &mut Files)?;

	Files.sort();

	let mut Stale = false;

	for File in &Files {
		if Has_Esm_Syntax(&std::fs::read_to_string(File).map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot read {}: {Cause}",
				File.display()
			)
		})?) {
			Stale = true;

			break;
		}
	}

	if !Stale {
		Ensure_Strict(Out)?;

		return Ok((Files.len(), false));
	}

	let Absolute = Hosted::File::Canonical::Resolve(Out).map_err(|Cause| {
		anyhow::anyhow!(
			"test extension: canonicalize {}: {Cause}",
			Out.display()
		)
	})?;

	let Out_Plain = Absolute.as_path();

	let mut Entries: Vec<PathBuf> = Vec::new();

	for File in &Files {
		Entries.push(Out_Plain.join(File.strip_prefix(Out).map_err(
			|Cause| {
				anyhow::anyhow!(
					"test extension: relative path {}: {Cause}",
					File.display()
				)
			},
		)?));
	}

	let Temp = std::env::temp_dir().join(format!(
		"land-test-ext-cjs-{}-{}",
		std::process::id(),
		NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	));

	let _ = std::fs::remove_dir_all(&Temp);

	std::fs::create_dir_all(&Temp).map_err(|Cause| {
		anyhow::anyhow!(
			"test extension: cannot create {}: {Cause}",
			Temp.display()
		)
	})?;

	let mut External: Vec<String> = vec!["*.json".to_string()];

	for Pattern in Escape {
		External.push((*Pattern).to_string());
	}

	if let Err(Cause) =
		crate::Bundler::Run::Fn(crate::Bundler::Options::BundlerOptionsRow {
			Alias: Vec::new(),

			Banner: None,

			CWD: Some(Out_Plain.to_path_buf()),

			CodeSplitting: None,

			Define: Vec::new(),

			Entries,

			EntryFileNames: None,

			EntryNames: Vec::new(),

			External,

			ExternalBare: true,

			Format: Some(rolldown::OutputFormat::Cjs),

			KeepNames: false,

			Minify: false,

			ModuleTypes: Vec::new(),

			OutDir: Some(Temp.clone()),

			OutFile: None,

			Platform: Some(rolldown::Platform::Node),

			PreserveModules: true,

			PreserveModulesRoot: Some(Out_Plain.to_string_lossy().into_owned()),

			SourceMap: None,

			Target: None,

			TreeShaking: false,
		}) {
		let _ = std::fs::remove_dir_all(&Temp);

		return Err(anyhow::anyhow!(
			"test extension: convert {} to CommonJS: {Cause}",
			Out.display()
		));
	}

	let Copied = Copy_Js(&Temp, &Temp, Out_Plain)?;

	let _ = std::fs::remove_dir_all(&Temp);

	if Copied == 0 {
		return Err(anyhow::anyhow!(
			"test extension: CommonJS conversion of {} emitted no modules",
			Out.display()
		));
	}

	let Out_Text = Out_Plain.to_string_lossy().replace('\\', "/");

	let Out_Text = Out_Text.trim_end_matches('/').to_string();

	let mut Final_Files: Vec<PathBuf> = Vec::new();

	Collect_Js(Out_Plain, &mut Final_Files)?;

	Final_Files.sort();

	for File in &Final_Files {
		let Relative = File
			.strip_prefix(Out_Plain)
			.or_else(|_| File.strip_prefix(Out))
			.unwrap_or(File)
			.to_string_lossy()
			.replace('\\', "/");

		let Comment = format!("// {Out_Text}/{Relative}");

		let Text = std::fs::read_to_string(File).map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot read {}: {Cause}",
				File.display()
			)
		})?;

		let Lines: Vec<&str> =
			Text.lines().filter(|Line| Line.trim() != Comment).collect();

		let mut Cleaned = format!("{}\n", Lines.join("\n"));

		if !Has_Strict_Directive(&Cleaned) {
			Cleaned = format!("\"use strict\";\n{Cleaned}");
		}

		if Cleaned != Text {
			Hosted::File::WriteChanged::Fn(File, &Cleaned).map_err(
				|Cause| {
					anyhow::anyhow!(
						"test extension: cannot write {}: {Cause}",
						File.display()
					)
				},
			)?;
		}
	}

	for File in &Final_Files {
		if Has_Esm_Syntax(&std::fs::read_to_string(File).map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot read {}: {Cause}",
				File.display()
			)
		})?) {
			return Err(anyhow::anyhow!(
				"test extension: CommonJS conversion left ESM syntax in {}",
				File.display()
			));
		}
	}

	Ok((Copied, true))
}

/// Whether `Text` begins with a `"use strict"` / `'use strict'` directive.
///
/// Rolldown's CommonJS output for these extension modules does not emit the
/// directive, while upstream `tsc` does. The web extension host evaluates the
/// CommonJS test module body with `new Function("module", "exports",
/// "require", source)`; without the directive the body is sloppy mode and
/// assignments that upstream tests expect to throw silently no-op.
pub fn Has_Strict_Directive(Text: &str) -> bool {
	let First = Text
		.trim_start_matches('\u{feff}')
		.trim_start()
		.lines()
		.next()
		.unwrap_or("")
		.trim();

	First == "\"use strict\";" || First == "'use strict';"
}

/// Prepend `"use strict";\n` to every `.js` file below `Root` that lacks it.
fn Ensure_Strict(Root: &Path) -> anyhow::Result<()> {
	let mut Files: Vec<PathBuf> = Vec::new();

	Collect_Js(Root, &mut Files)?;

	Files.sort();

	for File in Files {
		let Text = std::fs::read_to_string(&File).map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot read {}: {Cause}",
				File.display()
			)
		})?;

		if Has_Strict_Directive(&Text) {
			continue;
		}

		Hosted::File::WriteChanged::Fn(
			&File,
			&format!("\"use strict\";\n{Text}"),
		)
		.map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot write {}: {Cause}",
				File.display()
			)
		})?;
	}

	Ok(())
}

/// Remove stale OXC source maps below a converted output root.
fn Remove_Maps(Root: &Path) -> anyhow::Result<()> {
	if !Root.is_dir() {
		return Ok(());
	}

	for Entry in walkdir::WalkDir::new(Root).sort_by_file_name() {
		let Entry = Entry.map_err(|Cause| {
			anyhow::anyhow!(
				"test extension: cannot walk {}: {Cause}",
				Root.display()
			)
		})?;

		if Entry.file_type().is_file()
			&& Entry.path().to_string_lossy().ends_with(".js.map")
		{
			std::fs::remove_file(Entry.path()).map_err(|Cause| {
				anyhow::anyhow!(
					"test extension: cannot remove stale map {}: {Cause}",
					Entry.path().display()
				)
			})?;
		}
	}

	Ok(())
}

static NEXT: std::sync::atomic::AtomicU64 =
	std::sync::atomic::AtomicU64::new(0);

/// Build the additive `extensions` block of the staged test manifest.
pub fn Manifest_Value(
	Report: &Report,

	Unavailable: &BBTreeMap<String, String>,
) -> serde_json::Value {
	let Runner_Reason = Unavailable.get("extension-runner").cloned();

	let mut Modules_JSON: Vec<serde_json::Value> = Vec::new();

	let mut Helpers_JSON: Vec<serde_json::Value> = Vec::new();

	let mut Generated_JSON: Vec<serde_json::Value> = Vec::new();

	let mut Suite_Modules: BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	let mut Suite_Tests: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Suite_Helpers: BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Unavailable_Count = 0usize;

	for Each in &Report.Modules {
		match Each.Kind {
			"test" => {
				let Module = Each.Module.clone().unwrap_or_default();

				if let Some(Suite) = &Each.Suite {
					Suite_Modules
						.entry(Suite.clone())
						.or_default()
						.push(Module.clone());

					*Suite_Tests.entry(Suite.clone()).or_insert(0) += 1;
				}

				let Reason = Runner_Reason
					.clone()
					.or_else(|| Unavailable.get(&Module).cloned());

				if Reason.is_some() {
					Unavailable_Count += 1;
				}

				Modules_JSON.push(serde_json::json!({
					"bytes": Each.Output_Bytes,
					"compiled": true,
					"extension": Each.Extension,
					"format": Each.Format,
					"kind": "test",
					"module": Module,
					"output": Each.Output,
					"provenance": {
						"map": false,
						"outputSHA256": Each.Output_SHA256,
						"sourceSHA256": Each.Source_SHA256,
					},
					"runtime": match Reason {
						Some(Why) => serde_json::json!({
							"available": false,
							"reason": Why,
						}),
						None => serde_json::json!({ "available": true }),
					},
					"source": Each.Source,
					"status": "compiled",
					"suite": Each.Suite,
				}));
			},

			"helper" => {
				if let Some(Suite) = &Each.Suite {
					*Suite_Helpers.entry(Suite.clone()).or_insert(0) += 1;
				}

				Helpers_JSON.push(serde_json::json!({
					"bytes": Each.Output_Bytes,
					"extension": Each.Extension,
					"format": Each.Format,
					"kind": "helper",
					"output": Each.Output,
					"provenance": {
						"map": false,
						"outputSHA256": Each.Output_SHA256,
						"sourceSHA256": Each.Source_SHA256,
					},
					"source": Each.Source,
					"suite": Each.Suite,
				}));
			},

			_ => {
				Generated_JSON.push(serde_json::json!({
					"bytes": Each.Output_Bytes,
					"extension": Each.Extension,
					"format": Each.Format,
					"kind": "generated",
					"output": Each.Output,
					"provenance": {
						"outputSHA256": Each.Output_SHA256,
					},
				}));
			},
		}
	}

	Modules_JSON.sort_by(|A, B| {
		A["module"]
			.as_str()
			.unwrap_or("")
			.cmp(B["module"].as_str().unwrap_or(""))
	});

	Helpers_JSON.sort_by(|A, B| {
		A["output"]
			.as_str()
			.unwrap_or("")
			.cmp(B["output"].as_str().unwrap_or(""))
	});

	Generated_JSON.sort_by(|A, B| {
		A["output"]
			.as_str()
			.unwrap_or("")
			.cmp(B["output"].as_str().unwrap_or(""))
	});

	let Suites_JSON: Vec<serde_json::Value> = Suites
		.iter()
		.map(|Each| {
			let Source_Root =
				Compile_Of(Each.Compile).map(|C| C.Source).unwrap_or("");

			serde_json::json!({
				"developmentPath": Each.Development_Path,
				"extension": Each.Extension,
				"helpers": Suite_Helpers.get(Each.ID).copied().unwrap_or(0),
				"id": Each.ID,
				"launch": {
					"arguments": Compose_Launch_Arguments(Each),
					"payload": Compose_Web_Payload_Pairs(Each),
					"proposedApi": Resolve_Proposed_API_Grants(Each),
					"workspaceKind": Resolve_Workspace_Kind(Each),
				},
				"modules": Suite_Modules.get(Each.ID).cloned().unwrap_or_default(),
				"sourceRoot": Source_Root,
				"tests": Suite_Tests.get(Each.ID).copied().unwrap_or(0),
				"testsPath": Each.Tests_Path,
				"workspace": Each.Workspace,
			})
		})
		.collect();

	let Fixtures_JSON: Vec<serde_json::Value> = Report
		.Fixtures
		.iter()
		.map(|Each| {
			serde_json::json!({
				"bytes": Each.Bytes,
				"path": Each.Path,
				"sha256": Each.SHA256,
			})
		})
		.collect();

	let Runner_JSON: Vec<serde_json::Value> = Report
		.Runner
		.iter()
		.map(|Each| {
			serde_json::json!({
				"bytes": Each.Bytes,
				"path": Each.Path,
				"sha256": Each.SHA256,
			})
		})
		.collect();

	serde_json::json!({
		"fixtures": Fixtures_JSON,
		"generated": Generated_JSON,
		"generator": "Rest Test::Build::Extension",
		"helpers": Helpers_JSON,
		"modules": Modules_JSON,
		"runner": {
			"entry": "test/integration/electron/testrunner.js",
			"files": Runner_JSON,
			"nodePath": "test-runtime/node_modules",
			"package": "test/package.json",
		},
		"schema": 1,
		"suites": Suites_JSON,
		"summary": {
			"compiled": Report.Compiled(),
			"fixtures": Report.Fixtures.len(),
			"generated": Report.Generated(),
			"helpers": Report.Helpers(),
			"runner": Report.Runner.len(),
			"suites": Suites.len(),
			"tests": Report.Tests(),
			"unavailable": Unavailable_Count,
		},
	})
}
