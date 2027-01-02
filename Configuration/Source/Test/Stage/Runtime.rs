//! # Test::Stage::Runtime: stage test-only packages and read-only source fixtures
//!
//! ## Contract
//!
//! - `Fixtures`: the curated upstream `src/` files and directories that the
//!   Node lane's compiled tests open relative to their real module path or to
//!   the fixture root's sibling `src/` tree. Only these paths are copied; the
//!   rest of the upstream `src/` tree is never staged.
//! - `Packages`: the upstream test-only runtime packages and the manifest
//!   modules that need each one when it is unavailable. `@vscode/diff`,
//!   `@microsoft/dev-tunnels-ssh`, `asar`, `@anthropic-ai/claude-agent-sdk` and
//!   `jschardet` are staged from the workspace pnpm virtual store
//!   (`<repo>/node_modules/.pnpm`, or `LandTestPnpmStore`) with their runtime
//!   dependency closure. `jschardet` is staged at the upstream `3.1.4` pin so
//!   the Node lane can override the newer product `4.1.0` copy for encoding
//!   tests; a missing pin is reported unavailable and never silently replaced
//!   by the product version.
//! - `Extension_Packages`: the extension-host test-only packages staged into
//!   the same `test-runtime/node_modules` directory: `mocha`, `glob` (drift to
//!   the callback-compatible store version), `source-map-support`, `sinon`,
//!   `node-forge`, `straightforward` and `@vscode/internal-github`. Their
//!   unavailable reasons go to `Report.Extension_Unavailable` (and
//!   `test-runtime.json` `extensionUnavailable`), never to the unit
//!   `Unavailable` map; `extension-runner` is the manifest-wide pseudo module.
//! - `Fn(<Target>, <Upstream>, <Store>) -> anyhow::Result<Report>`: plans the
//!   runtime companion (fixtures with their SHA-256 digests, packages with
//!   their resolved version and dependency closure), computes one
//!   content-addressed `Digest` over that plan, and either reuses a previously
//!   staged tree whose `test-runtime.json` carries the same digest and whose
//!   outputs are all present (`Report.Reused = true`), or removes the stale
//!   test-only outputs (`<Target>/src`, `<Target>/test-runtime`,
//!   `<Target>/test-runtime.json`), copies every selected fixture below
//!   `<Target>/src/<relative>`, copies every planned package and its closure
//!   into `<Target>/test-runtime/node_modules/<name>`, and writes
//!   `<Target>/test-runtime.json` (schema 1): `{schema, generator, digest,
//!   fixtures:{root, files, digests}, modules:{root, entries, packages},
//!   unavailable:{module: reason}}`. Returns the report; writes nothing into
//!   `<Target>/out` or `<Target>/node_modules`.
//! - `Maybe_Fn(<Enabled>, <Target>, <Upstream>, <Store>)`: returns `Ok(None)`
//!   without reading or writing any path when `<Enabled>` is false, so the
//!   default-off path performs no staging work (mechanism: early return before
//!   any filesystem access).
//! - `MUST` refuse an unsafe relative fixture path (absolute, drive/colon,
//!   backslash, empty/`.`/`..` segment, NUL, or outside `vs/`) and a missing
//!   curated fixture source as `Err`.
//! - `MUST` be deterministic: store candidates are enumerated in sorted path
//!   order, closure dependencies are visited in sorted order, the highest
//!   satisfying version wins (ties break on the lexicographically smallest
//!   store path), and the manifest lists fixtures, modules and packages in
//!   sorted/catalog order. A second run with the same inputs is a verified
//!   cache hit and leaves byte-identical JSON.
//! - `MUST` keep strict pins strict: a package with `Allow_Drift = false` is
//!   only staged when the store holds a version satisfying its requested
//!   pin/range; a missing or non-satisfying version marks its modules
//!   unavailable instead of staging a different version.
//! - `MUST` write the manifest last, atomically and only when its bytes changed
//!   (`Hosted::File::Writes::WriteAtomic` after a byte comparison), so a failed or
//!   interrupted pass never publishes a manifest claiming a complete runtime.
//!
//! ## Limits
//!
//! - The fixture list is curated from the pinned upstream tests; a fixture read
//!   from a path not listed here is not staged. A missing listed fixture fails
//!   the stage instead of silently omitting it.
//! - Package availability is decided from the local pnpm virtual store only; no
//!   network install is attempted. A staged version that differs from an exact
//!   upstream pin is recorded in `packages[].drift`/`note` only for packages
//!   that allow drift (`@vscode/diff`, whose upstream pin is a prerelease).
//! - The cache is a whole-plan cache: when the plan digest changes the stale
//!   `src/` and `test-runtime/` siblings are removed and restaged; when it
//!   matches, every listed fixture is re-hashed against its planned SHA-256 and
//!   every planned package manifest is verified to exist before the outputs are
//!   reused. It never trusts a partial or tampered tree.
//! - This leaf writes siblings of `out/` under `<Target>`; the Node lane must
//!   consume `test-runtime.json` to merge `src/` over its upstream source
//!   fallback and to expose `test-runtime/node_modules` entries. Product
//!   packaging selects named paths and never copies these siblings.
//! - Records one `Rest.Asset.Runtime` `Hosted::Stage` row around the staging
//!   batch with wall, CPU and peak working set for the Asset workload, input
//!   digest = plan digest and Hit/Current when the verified tree is reused or
//!   Miss/Cold when it is restaged; telemetry is best-effort observation and
//!   never changes the returned report or error.
//!
//! Because: tests compiled into `<Target>/out` resolve sibling `src/` fixtures
//! from their real path and import packages from `node_modules`, while the
//! product tree must stay free of test-only modules.

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

/// Schema version of `<Target>/test-runtime.json`.
pub const Schema: u32 = 1;

/// Generator recorded in `<Target>/test-runtime.json`.
pub const Generator: &str = "Rest Test::Stage";

/// Staging layout/selection version mixed into the runtime digest; bump when
/// the staged tree layout or the selection semantics change.
const Layout_Version: &str = "land-test-runtime/1";

/// Sibling directory holding the staged `src/` fixture overlay.
pub const Fixtures_Dir: &str = "src";

/// Sibling directory holding test-only package modules.
pub const Modules_Dir: &str = "test-runtime/node_modules";

/// Sibling JSON describing the runtime companion.
pub const Manifest_File: &str = "test-runtime.json";

/// One curated read-only upstream source fixture.
#[derive(Clone, Copy)]
pub struct Fixture {
	/// Path relative to the upstream `src/` root and to `<Target>/src`.
	pub Path: &'static str,

	/// Copy the whole directory recursively when true, else the single file.
	pub Directory: bool,
}

/// The upstream source fixtures the Node lane's tests read.
pub const Fixtures: &[Fixture] = &[
	Fixture {
		Directory: false,

		Path: "vs/code/browser/workbench/callback.html",
	},
	Fixture { Directory: true, Path: "vs/editor/test/node/diffing/fixtures" },
	Fixture {
		Directory: true,

		Path: "vs/platform/agentHost/test/node/test-cases",
	},
	Fixture {
		Directory: true,

		Path: "vs/workbench/contrib/editTelemetry/test/node/data",
	},
	Fixture {
		Directory: false,

		Path: "vs/workbench/contrib/webview/browser/pre/index.html",
	},
	Fixture {
		Directory: false,

		Path: "vs/workbench/contrib/webview/browser/pre/service-worker.js",
	},
];

/// One upstream test-only package and the modules that need it.
#[derive(Clone, Copy)]
pub struct Package {
	/// Upstream package name.
	pub Name: &'static str,

	/// Upstream requested version/range, for reporting drift.
	pub Requested: &'static str,

	/// Manifest modules that cannot load without this package.
	pub Modules: &'static [&'static str],

	/// Whether a store version outside `Requested` may be staged with a drift
	/// note. Strict pins (`false`) report the affected modules unavailable
	/// instead of substituting a different version.
	pub Allow_Drift: bool,
}

/// The upstream test-only packages considered by the stage.
pub const Packages: &[Package] = &[
	Package {
		Modules: &[
			"vs/editor/test/common/services/editorWebWorker.test",
			"vs/editor/test/node/diffing/fixtures.test",
		],

		Name: "@vscode/diff",

		Requested: "0.0.2-184",

		// Upstream pins a prerelease; an older store copy is staged with a
		// drift note rather than hiding the dependency from the Node lane.
		Allow_Drift: true,
	},
	Package {
		Modules: &[
			"vs/platform/agentHost/test/node/tunnelAgentHostService.test",
		],

		Name: "@microsoft/dev-tunnels-ssh",

		Requested: "^3.12.22",

		Allow_Drift: false,
	},
	Package {
		Modules: &["vs/code/test/node/bootstrapESM.test"],

		Name: "asar",

		Requested: "^3.0.3",

		Allow_Drift: false,
	},
	Package {
		Modules: &[
			"vs/platform/agentHost/test/node/claudeServerToolMcpServer.test",
		],

		Name: "@anthropic-ai/claude-agent-sdk",

		Requested: "0.3.341",

		Allow_Drift: false,
	},
	Package {
		Modules: &[
			"vs/workbench/services/textfile/test/node/encoding/encoding.test",
		],

		Name: "jschardet",

		// The product tree carries 4.1.0; the encoding tests need the
		// upstream 3.1.4 pin, so this package never drifts.
		Requested: "3.1.4",

		Allow_Drift: false,
	},
];

/// The upstream extension-host test-only packages considered by the stage.
///
/// These are staged into the same `<Target>/test-runtime/node_modules`
/// directory as the unit packages. The runner exposes that directory to
/// Node's CommonJS resolution (`NODE_PATH`) so
/// `test/integration/electron/testrunner.js` finds `mocha`, `glob` and
/// `source-map-support`, and the extension test modules find `sinon`,
/// `node-forge`, `straightforward` and the host-provided
/// `@vscode/internal-github`. `extension-runner` is the manifest-wide pseudo
/// module whose unavailability disables every extension test row.
pub const Extension_Packages: &[Package] = &[
	Package {
		Allow_Drift: false,

		Modules: &["extension-runner"],

		Name: "mocha",

		Requested: "^10.8.2",
	},
	Package {
		// Upstream declares `glob ^5.0.15`; the workspace store carries the
		// callback-compatible 8.1.0, which is staged with a drift note.
		Allow_Drift: true,

		Modules: &["extension-runner"],

		Name: "glob",

		Requested: "^5.0.15",
	},
	Package {
		Allow_Drift: false,

		Modules: &["extension-runner"],

		Name: "source-map-support",

		Requested: "^0.5.21",
	},
	Package {
		Allow_Drift: false,

		Modules: &[
			"extensions/typescript-language-features/out/test/unit/notificationSecurity.test",
			"extensions/typescript-language-features/out/test/unit/suggestNativePreview.test",
			"extensions/git/out/test/cloneManager.test",
			"extensions/git/out/test/decorationProvider.test",
			"extensions/git/out/test/deleteWorktree.test",
			"extensions/git/out/test/model.test",
			"extensions/git/out/test/modelConfiguration.test",
			"extensions/git/out/test/smoke.test",
			"extensions/ipynb/out/test/clearOutputs.test",
			"extensions/ipynb/out/test/notebookModelStoreSync.test",
			"extensions/ipynb/out/test/serializers.test",
		],

		Name: "sinon",

		Requested: "^12.0.1",
	},
	Package {
		Allow_Drift: false,

		Modules: &[
			"extensions/vscode-api-tests/out/singlefolder-tests/proxy.test",
		],

		Name: "node-forge",

		Requested: "^1.4.4",
	},
	Package {
		Allow_Drift: false,

		Modules: &[
			"extensions/vscode-api-tests/out/singlefolder-tests/proxy.test",
		],

		Name: "straightforward",

		Requested: "^4.2.2",
	},
	Package {
		Allow_Drift: true,

		Modules: &[
			"extensions/configuration-editing/out/test/importExportProfiles.test",
		],

		Name: "@vscode/internal-github",

		Requested: "^0.0.1",
	},
];

/// One package's staging outcome.
#[derive(Clone, Debug)]
pub struct Package_Status {
	/// Upstream package name.
	pub Name: String,

	/// Upstream requested version/range.
	pub Requested: &'static str,

	/// Staged version, when available.
	pub Version: Option<String>,

	/// Whether the package was staged from the pnpm store.
	pub Available: bool,

	/// Whether the staged version differs from the exact upstream pin or does
	/// not satisfy the requested range.
	pub Drift: bool,

	/// Human-readable reason/note for drift or unavailability.
	pub Note: Option<String>,

	/// Content identity digest of the staged package (`name@version`).
	pub Digest: Option<String>,
}

/// What one runtime staging pass produced.
pub struct Report {
	/// Every staged fixture file, relative to `<Target>/src`, sorted.
	pub Fixtures: Vec<String>,

	/// SHA-256 digest of every staged fixture file, keyed by relative path.
	pub Fixture_Digests: BBTreeMap<String, String>,

	/// Every staged package name (direct and transitive), sorted.
	pub Modules: Vec<String>,

	/// Staging outcome for each considered package, in `Packages` order.
	pub Packages: Vec<Package_Status>,

	/// Manifest module id -> reason it cannot load without an unavailable
	/// test-only package.
	pub Unavailable: BBTreeMap<String, String>,

	/// Extension test module id (or `extension-runner`) -> reason it cannot
	/// load without an unavailable extension test-only package.
	pub Extension_Unavailable: BBTreeMap<String, String>,

	/// Content-addressed digest of the staging plan (fixture bytes, selected
	/// package versions and closure).
	pub Digest: String,

	/// True when a previous pass with the same digest was verified and reused.
	pub Reused: bool,
}

/// One package selected for staging.
struct Planned_Package {
	/// Package name from its manifest.
	Name: String,

	/// Package version from its manifest.
	Version: String,

	/// Canonical package directory in the pnpm virtual store.
	Directory: PathBuf,
}

/// Resolve the default pnpm virtual store from the upstream Editor root.
///
/// `Dependency` is `<repo>/Dependency/Microsoft/Dependency/Editor`, so four
/// parent steps reach the repository root. `LandTestPnpmStore` overrides it.
pub fn Store(Dependency: &str) -> String {
	if let Some(Override) =
		Hosted::Environment::Read::String("LandTestPnpmStore")
			.ok()
			.filter(|Each| !Each.trim().is_empty())
	{
		return Override;
	}

	Path::new(Dependency)
		.join("../../../..")
		.join("node_modules/.pnpm")
		.to_string_lossy()
		.replace('\\', "/")
}

/// Stage the runtime companion only when the test-mode gate is enabled.
pub fn Maybe_Fn(
	Enabled: bool,

	Target: &str,

	Upstream: &str,

	Store: &str,
) -> anyhow::Result<Option<Report>> {
	if !Enabled {
		return Ok(None);
	}

	Fn(Target, Upstream, Store).map(Some)
}

/// Stage fixtures and test-only modules and write `<Target>/test-runtime.json`.
pub fn Fn(Target: &str, Upstream: &str, Store: &str) -> anyhow::Result<Report> {
	let (Outcome, Measured) =
		Hosted::Stage::Measure(|| Fn_Inner(Target, Upstream, Store));

	let Detail = match &Outcome {
		Ok(Report) => {
			let (Cache, Why) = match Report.Reused {
				true => {
					(
						Hosted::Stage::Cache_Status::Hit,
						Hosted::Stage::Why_Rebuilt::Current,
					)
				},

				false => {
					(
						Hosted::Stage::Cache_Status::Miss,
						Hosted::Stage::Why_Rebuilt::Cold,
					)
				},
			};

			Hosted::Stage::Detail::New(Cache, Why)
				.With_Changed(!Report.Reused)
				.With_Input(Report.Digest.clone())
		},

		Err(_) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Unknown,
			)
			.With_Success(false)
		},
	};

	let _ = Hosted::Stage::Emit(Hosted::Stage::Record::From(
		"Rest.Asset.Runtime",
		"Element/Rest/Configuration/Source/Test/Stage/Runtime.rs",
		Measured,
		Detail,
	));

	Outcome
}

fn Fn_Inner(
	Target: &str,

	Upstream: &str,

	Store: &str,
) -> anyhow::Result<Report> {
	let Target_Path = Path::new(Target);

	if Target.trim().is_empty() {
		return Err(anyhow::anyhow!("test runtime: empty target root"));
	}

	let Source_Root = Path::new(Upstream).join("src");

	// ------------------------------------------------------------------
	// Plan the curated fixtures with their content digests.
	// ------------------------------------------------------------------
	let mut Fixture_Plan: BBTreeMap<String, (PathBuf, String)> =
		BBTreeMap::new();

	for Each in Fixtures {
		Validate_Relative(Each.Path)?;

		let From = Source_Root.join(Each.Path);

		match Each.Directory {
			true => {
				if !From.is_dir() {
					return Err(anyhow::anyhow!(
						"test runtime: curated fixture directory missing at {}",
						From.display()
					));
				}

				for Entry in walkdir::WalkDir::new(&From).sort_by_file_name() {
					let Entry = Entry.map_err(|Cause| {
						anyhow::anyhow!(
							"test runtime: cannot walk {}: {Cause}",
							From.display()
						)
					})?;

					if !Entry.file_type().is_file() {
						continue;
					}

					let Relative = Entry
						.path()
						.strip_prefix(&Source_Root)
						.map_err(|Cause| {
							anyhow::anyhow!(
								"test runtime: fixture escapes source root: {Cause}"
							)
						})?
						.to_string_lossy()
						.replace('\\', "/");

					Validate_Relative(&Relative)?;

					let Digest = Hosted::Digest::File::Fn(Entry.path())
						.map_err(|Cause| {
							anyhow::anyhow!(
								"test runtime: cannot digest fixture {}: {Cause}",
								Entry.path().display()
							)
						})?;

					Fixture_Plan
						.insert(Relative, (Entry.path().to_path_buf(), Digest));
				}
			},

			false => {
				if !From.is_file() {
					return Err(anyhow::anyhow!(
						"test runtime: curated fixture file missing at {}",
						From.display()
					));
				}

				let Digest =
					Hosted::Digest::File::Fn(&From).map_err(|Cause| {
						anyhow::anyhow!(
							"test runtime: cannot digest fixture {}: {Cause}",
							From.display()
						)
					})?;

				Fixture_Plan.insert(Each.Path.to_string(), (From, Digest));
			},
		}
	}

	let Fixture_Digests: BBTreeMap<String, String> = Fixture_Plan
		.iter()
		.map(|(Relative, (_, Digest))| (Relative.clone(), Digest.clone()))
		.collect();

	let Staged_Fixtures: Vec<String> =
		Fixture_Digests.keys().cloned().collect();

	// ------------------------------------------------------------------
	// Plan the test-only packages and their dependency closure.
	// ------------------------------------------------------------------
	let Store_Path = Path::new(Store);

	let mut Planned: Vec<Planned_Package> = Vec::new();

	let mut By_Name: BBTreeMap<String, PathBuf> = BBTreeMap::new();

	let mut Packages_Status: Vec<Package_Status> = Vec::new();

	let mut Unavailable: BBTreeMap<String, String> = BBTreeMap::new();

	let mut Extension_Unavailable: BBTreeMap<String, String> = BBTreeMap::new();

	for (Extension, Each) in Packages
		.iter()
		.map(|Each| (false, Each))
		.chain(Extension_Packages.iter().map(|Each| (true, Each)))
	{
		Validate_Package_Name(Each.Name)?;

		// Prefer a version satisfying the requested range. Only a package
		// that allows drift may fall back to another available store version;
		// a strict pin (jschardet 3.1.4, asar, claude-agent-sdk) reports its
		// modules unavailable rather than substituting the product copy.
		let Chosen = match Find_Package(Store_Path, Each.Name, Each.Requested) {
			Some((Version, Real)) => Some((Version, Real)),

			None => {
				match Each.Allow_Drift {
					true => Find_Package(Store_Path, Each.Name, ""),

					false => None,
				}
			},
		};

		match Chosen {
			Some((Version, Real)) => {
				let mut Visited: BBTreeSet<PathBuf> = BBTreeSet::new();

				Plan_Closure(
					Store_Path,
					&Real,
					&mut Planned,
					&mut Visited,
					&mut By_Name,
				)?;

				let Drift = (Exact_Pin(Each.Requested)
					&& Each.Requested != Version.as_str())
					|| !Satisfies(&Version, Each.Requested);

				let Note = match Drift {
					true => {
						Some(format!(
							"staged {Version} differs from requested {}",
							Each.Requested
						))
					},

					false => None,
				};

				Packages_Status.push(Package_Status {
					Available: true,

					Digest: Some(Package_Digest(Each.Name, &Version)),

					Drift,

					Name: Each.Name.to_string(),

					Note,

					Requested: Each.Requested,

					Version: Some(Version),
				});
			},

			None => {
				let Why = format!(
					"no version satisfying {} found in pnpm store {}",
					Each.Requested,
					Store_Path.display()
				);

				for Module in Each.Modules {
					let Reason = format!(
						"test-only package `{}` ({}) is not staged: {Why}",
						Each.Name, Each.Requested
					);

					if Extension {
						Extension_Unavailable
							.insert((*Module).to_string(), Reason);
					} else {
						Unavailable.insert((*Module).to_string(), Reason);
					}
				}

				Packages_Status.push(Package_Status {
					Available: false,

					Digest: None,

					Drift: false,

					Name: Each.Name.to_string(),

					Note: Some(Why),

					Requested: Each.Requested,

					Version: None,
				});
			},
		}
	}

	let mut Staged_Modules: BBTreeSet<String> = BBTreeSet::new();

	for Each in &Planned {
		Staged_Modules.insert(Each.Name.clone());
	}

	// ------------------------------------------------------------------
	// Content-addressed plan digest.
	// ------------------------------------------------------------------
	let mut Material: Vec<u8> = Vec::new();

	Material.extend_from_slice(Layout_Version.as_bytes());

	Material.push(0);

	Material.extend_from_slice(Generator.as_bytes());

	Material.push(0);

	Material.extend_from_slice(format!("schema={Schema}").as_bytes());

	Material.push(0);

	for (Relative, Digest) in &Fixture_Digests {
		Material.extend_from_slice(b"fixture\0");

		Material.extend_from_slice(Relative.as_bytes());

		Material.push(0);

		Material.extend_from_slice(Digest.as_bytes());

		Material.push(b'\n');
	}

	let mut Ordered_Planned: Vec<&Planned_Package> = Planned.iter().collect();

	Ordered_Planned.sort_by(|A, B| {
		A.Name.cmp(&B.Name).then_with(|| A.Version.cmp(&B.Version))
	});

	for Each in &Ordered_Planned {
		Material.extend_from_slice(b"package\0");

		Material.extend_from_slice(Each.Name.as_bytes());

		Material.push(b'@');

		Material.extend_from_slice(Each.Version.as_bytes());

		Material.push(b'\n');
	}

	for Each in &Packages_Status {
		Material.extend_from_slice(b"consider\0");

		Material.extend_from_slice(Each.Name.as_bytes());

		Material.push(0);

		Material.extend_from_slice(Each.Requested.as_bytes());

		Material.push(0);

		Material.extend_from_slice(match Each.Available {
			true => b"available",

			false => b"unavailable",
		});

		Material.push(0);

		if let Some(Version) = &Each.Version {
			Material.extend_from_slice(Version.as_bytes());
		}

		Material.push(b'\n');
	}

	let Digest = Hosted::Digest::Bytes::Fn(&Material);

	let mut Report = Report {
		Digest: Digest.clone(),

		Extension_Unavailable,

		Fixture_Digests,

		Fixtures: Staged_Fixtures,

		Modules: Staged_Modules.into_iter().collect(),

		Packages: Packages_Status,

		Reused: false,

		Unavailable,
	};

	let Packages_JSON:Vec<serde_json::Value> = Report
		.Packages
		.iter()
		.map(|Each| {
			serde_json::json!({
				"available": Each.Available,
				"digest": Each.Digest,
				"drift": Each.Drift,
				"name": Each.Name,
				"note": Each.Note,
				"requested": Each.Requested,
				"source": match Each.Available { true => Some("pnpm-store"), false => None },
				"version": Each.Version,
			})
		})
		.collect();

	let Document = serde_json::json!({
		"digest": &Report.Digest,
		"extensionUnavailable": &Report.Extension_Unavailable,
		"fixtures": {
			"digests": &Report.Fixture_Digests,
			"files": &Report.Fixtures,
			"root": Fixtures_Dir,
		},
		"generator": Generator,
		"modules": {
			"entries": &Report.Modules,
			"packages": Packages_JSON,
			"root": Modules_Dir,
		},
		"schema": Schema,
		"unavailable": &Report.Unavailable,
	});

	let Text = format!("{}\n", serde_json::to_string_pretty(&Document)?);

	let Manifest_Path = Target_Path.join(Manifest_File);

	// ------------------------------------------------------------------
	// Verified cache hit: same plan digest and every planned output present.
	// ------------------------------------------------------------------
	if Previous_Digest(&Manifest_Path).as_deref() == Some(Digest.as_str()) {
		let Fixture_Root = Target_Path.join(Fixtures_Dir);

		// Verify every staged fixture against its planned SHA-256, so a
		// truncated or tampered overlay is restaged instead of reused.
		let Fixtures_Present =
			Report.Fixture_Digests.iter().all(|(Relative, Expected)| {
				Hosted::Digest::File::Fn(&Fixture_Root.join(Relative))
					.map(|Found| &Found == Expected)
					.unwrap_or(false)
			});

		if Fixtures_Present
			&& Planned.iter().all(|Each| {
				Target_Path
					.join(Modules_Dir)
					.join(&Each.Name)
					.join("package.json")
					.is_file()
			}) {
			Write_Manifest(&Manifest_Path, &Text)?;

			Report.Reused = true;

			return Ok(Report);
		}
	}

	// ------------------------------------------------------------------
	// Plan changed (or outputs incomplete): remove stale test-only outputs,
	// copy the planned fixtures and packages, then commit the manifest last.
	// ------------------------------------------------------------------
	for Stale in [Fixtures_Dir, "test-runtime"] {
		let Path = Target_Path.join(Stale);

		if Path.is_dir() {
			std::fs::remove_dir_all(&Path).map_err(|Cause| {
				anyhow::anyhow!(
					"test runtime: cannot remove stale {}: {Cause}",
					Path.display()
				)
			})?;
		}
	}

	if Manifest_Path.is_file() {
		std::fs::remove_file(&Manifest_Path).map_err(|Cause| {
			anyhow::anyhow!(
				"test runtime: cannot remove stale {}: {Cause}",
				Manifest_Path.display()
			)
		})?;
	}

	let Fixture_Root = Target_Path.join(Fixtures_Dir);

	for (Relative, (From, _Digest)) in &Fixture_Plan {
		Copy_File(From, &Fixture_Root.join(Relative))?;
	}

	let Modules_Root = Target_Path.join(Modules_Dir);

	for Each in &Planned {
		Copy_Dir(&Each.Directory, &Modules_Root.join(&Each.Name))?;
	}

	Write_Manifest(&Manifest_Path, &Text)?;

	Ok(Report)
}

/// Refuse a relative fixture path that could escape `<Target>/src` or name a
/// drive/device path.
pub(super) fn Validate_Relative(Relative: &str) -> anyhow::Result<()> {
	if !Relative.starts_with("vs/")
		|| Relative.contains('\\')
		|| Relative.contains(':')
		|| Relative.contains('\0')
		|| {
			let Eliminated: Vec<&str> = Relative.split('/').collect();

			Eliminated
		}
		.iter()
		.any(|Each| Each.is_empty() || *Each == "." || *Each == "..")
	{
		return Err(anyhow::anyhow!(
			"test runtime: refused unsafe relative path `{Relative}`"
		));
	}

	Ok(())
}

/// Refuse a package name that could escape the modules directory.
pub(super) fn Validate_Package_Name(Name: &str) -> anyhow::Result<()> {
	let Segments: Vec<&str> = Name.split('/').collect();

	let Scoped = Name.starts_with('@');

	if Name.is_empty()
		|| Name.contains('\\')
		|| Name.contains(':')
		|| Name.contains('\0')
		|| (Scoped && Segments.len() != 2)
		|| (!Scoped && Segments.len() != 1)
		|| Segments.iter().any(|Each| {
			Each.is_empty()
				|| *Each == "."
				|| *Each == ".."
				|| (Scoped && Segments[0].len() < 2)
		}) {
		return Err(anyhow::anyhow!(
			"test runtime: refused unsafe package name `{Name}`"
		));
	}

	Ok(())
}

/// The digest recorded in an existing `<Target>/test-runtime.json`, when that
/// file is valid JSON carrying a string `digest`.
fn Previous_Digest(At: &Path) -> Option<String> {
	{
		let File = std::fs::File::open(At).ok()?;

		let Eliminated: serde_json::Value =
			serde_json::from_reader(std::io::BufReader::new(File)).ok()?;

		Eliminated
	}
	.get("digest")
	.and_then(|Each| Each.as_str())
	.map(str::to_string)
}

/// Write the manifest atomically, skipping identical bytes so a cache hit does
/// not churn the file.
fn Write_Manifest(At: &Path, Text: &str) -> anyhow::Result<()> {
	Hosted::File::Writes::WriteChanged::Fn(At, Text).map(|_| ()).map_err(|Cause| {
		anyhow::anyhow!("test runtime: cannot write {}: {Cause}", At.display())
	})
}

/// Content identity digest of one staged package (`name@version`).
fn Package_Digest(Name: &str, Version: &str) -> String {
	Hosted::Digest::Bytes::Fn(format!("{Name}@{Version}\n").as_bytes())
}

/// Copy one file, creating its parent directories.
fn Copy_File(From: &Path, To: &Path) -> anyhow::Result<()> {
	Hosted::File::Writes::Copy::Fn(From, To).map_err(|Cause| {
		anyhow::anyhow!(
			"test runtime: cannot copy {} -> {}: {Cause}",
			From.display(),
			To.display()
		)
	})
}

/// Copy one package directory recursively, skipping nested `node_modules` and
/// non-regular files. Package files are read-only for tests, so they are
/// hard-linked when the store and target share a volume; that avoids physically
/// duplicating large optional platform binaries while keeping the test-runtime
/// tree self-contained. Falls back to a byte copy across volumes.
fn Copy_Dir(From: &Path, To: &Path) -> anyhow::Result<()> {
	for Entry in walkdir::WalkDir::new(From).sort_by_file_name() {
		let Entry = Entry.map_err(|Cause| {
			anyhow::anyhow!(
				"test runtime: cannot walk package {}: {Cause}",
				From.display()
			)
		})?;

		let Relative = Entry
			.path()
			.strip_prefix(From)
			.map_err(|Cause| anyhow::anyhow!("test runtime: {Cause}"))?;

		if Relative.components().any(|Each| Each.as_os_str() == "node_modules")
		{
			continue;
		}

		let Destination = To.join(Relative);

		if Entry.file_type().is_dir() {
			std::fs::create_dir_all(&Destination).map_err(|Cause| {
				anyhow::anyhow!(
					"test runtime: cannot create {}: {Cause}",
					Destination.display()
				)
			})?;
		} else if Entry.file_type().is_file() {
			if let Some(Parent) = Destination.parent() {
				std::fs::create_dir_all(Parent).map_err(|Cause| {
					anyhow::anyhow!(
						"test runtime: cannot create {}: {Cause}",
						Parent.display()
					)
				})?;
			}

			if std::fs::hard_link(Entry.path(), &Destination).is_err() {
				Copy_File(Entry.path(), &Destination)?;
			}
		}
	}

	Ok(())
}

/// Plan a package and every runtime dependency reachable from its pnpm virtual
/// store sibling links or its `dependencies` manifest, avoiding cycles.
///
/// Traversal is deterministic: virtual-store entries, scoped children and
/// manifest dependencies are visited in sorted order, and the first planned
/// version of a package name wins.
fn Plan_Closure(
	Store: &Path,

	Real: &Path,

	Planned: &mut Vec<Planned_Package>,

	Visited: &mut BBTreeSet<PathBuf>,

	By_Name: &mut BBTreeMap<String, PathBuf>,
) -> anyhow::Result<()> {
	let Canonical = Hosted::File::Reads::Canonical::Fn(Real);

	if !Visited.insert(Canonical.clone()) {
		return Ok(());
	}

	let (Name, Version, Dependencies) = Read_Package(&Canonical)?;

	Validate_Package_Name(&Name)?;

	if !By_Name.contains_key(&Name) {
		By_Name.insert(Name.clone(), Canonical.clone());

		Planned.push(Planned_Package {
			Directory: Canonical.clone(),

			Name,

			Version,
		});
	}

	let mut Dependencies_Dirs: Vec<PathBuf> = Vec::new();

	if let Some(Virtual) = Virtual_Node_Modules(&Canonical) {
		let mut Entries: Vec<PathBuf> = std::fs::read_dir(&Virtual)
			.map_err(|Cause| {
				anyhow::anyhow!(
					"test runtime: cannot read {}: {Cause}",
					Virtual.display()
				)
			})?
			.flatten()
			.map(|Each| Each.path())
			.collect();

		Entries.sort();

		for Entry in Entries {
			let Some(File_Name) = Entry
				.file_name()
				.map(|Each| Each.to_string_lossy().into_owned())
			else {
				continue;
			};

			if File_Name.starts_with('.') {
				continue;
			}

			if File_Name.starts_with('@') {
				let mut Children: Vec<PathBuf> = std::fs::read_dir(&Entry)
					.map(|It| It.flatten().map(|Each| Each.path()).collect())
					.unwrap_or_default();

				Children.sort();

				for Child in Children {
					Push_Package_Dir(
						&Child,
						&Canonical,
						&mut Dependencies_Dirs,
					);
				}
			} else {
				Push_Package_Dir(&Entry, &Canonical, &mut Dependencies_Dirs);
			}
		}
	}

	// Supplement missing sibling links from the package manifest (also the
	// path used by tests with a synthetic store that has no links).
	for (Dep_Name, Range) in Dependencies {
		if Dependencies_Dirs.iter().any(|Each| {
			Read_Package(Each)
				.map(|(Found, ..)| Found == Dep_Name)
				.unwrap_or(false)
		}) {
			continue;
		}

		if let Some((_Version, Found)) = Find_Package(Store, &Dep_Name, &Range)
		{
			if let Ok(Real) = Hosted::File::Reads::Canonical::Resolve(&Found) {
				if !Dependencies_Dirs.iter().any(|Each| Each == &Real) {
					Dependencies_Dirs.push(Real);
				}
			}
		}
	}

	Dependencies_Dirs.sort();

	for Each in Dependencies_Dirs {
		Plan_Closure(Store, &Each, Planned, Visited, By_Name)?;
	}

	Ok(())
}

/// Push a resolved package directory if it is a package and not the current
/// one.
fn Push_Package_Dir(Candidate: &Path, Current: &Path, Into: &mut Vec<PathBuf>) {
	let Ok(Real) = Hosted::File::Reads::Canonical::Resolve(Candidate) else {
		return;
	};

	if Real == Current || !Real.is_dir() || !Real.join("package.json").is_file()
	{
		return;
	}

	if !Into.iter().any(|Each| Each == &Real) {
		Into.push(Real);
	}
}

/// The nearest ancestor of a real package directory that is named
/// `node_modules`.
fn Virtual_Node_Modules(Real: &Path) -> Option<PathBuf> {
	let mut Current = Real.parent()?;

	loop {
		if Current.file_name()? == "node_modules" {
			return Some(Current.to_path_buf());
		}

		Current = Current.parent()?;
	}
}

/// Read a package's name, version and dependency ranges (sorted by name).
fn Read_Package(
	Directory: &Path,
) -> anyhow::Result<(String, String, Vec<(String, String)>)> {
	let Path = Directory.join("package.json");

	let File = std::fs::File::open(&Path).map_err(|Cause| {
		anyhow::anyhow!(
			"test runtime: cannot read package manifest {}: {Cause}",
			Path.display()
		)
	})?;

	let JSON: serde_json::Value = serde_json::from_reader(
		std::io::BufReader::new(File),
	)
	.map_err(|Cause| {
		anyhow::anyhow!(
			"test runtime: invalid package manifest {}: {Cause}",
			Path.display()
		)
	})?;

	let Name = JSON["name"]
		.as_str()
		.ok_or_else(|| {
			anyhow::anyhow!(
				"test runtime: package manifest has no name: {}",
				Path.display()
			)
		})?
		.to_string();

	let Version = JSON["version"].as_str().unwrap_or("").to_string();

	let mut Dependencies: Vec<(String, String)> = JSON["dependencies"]
		.as_object()
		.map(|Map| {
			Map.iter()
				.filter_map(|(Key, Value)| {
					Value.as_str().map(|Range| (Key.clone(), Range.to_string()))
				})
				.collect()
		})
		.unwrap_or_default();

	Dependencies.sort();

	Ok((Name, Version, Dependencies))
}

/// Find the best store version of `Name` satisfying `Range`, returning
/// `(version, real directory)`.
///
/// pnpm 12 hashes long virtual-store directory names (for example
/// `@anthropic-ai+claude-agent-_db72462d...`), so the directory name is not a
/// reliable package-name prefix. Every candidate directory is checked through
/// its `node_modules/<Name>/package.json` name/version instead. Candidates are
/// enumerated in sorted path order and equal versions keep the first path, so
/// the answer never depends on filesystem enumeration order.
pub(super) fn Find_Package(
	Store: &Path,

	Name: &str,

	Range: &str,
) -> Option<(String, PathBuf)> {
	if !Store.is_dir() {
		return None;
	}

	let mut Candidates: Vec<PathBuf> = std::fs::read_dir(Store)
		.ok()?
		.flatten()
		.map(|Each| Each.path())
		.collect();

	Candidates.sort();

	let mut Best: Option<(String, PathBuf)> = None;

	for Each in Candidates {
		let Candidate = Each.join("node_modules").join(Name);

		if !Candidate.join("package.json").is_file() {
			continue;
		}

		let Ok((Found, Version, _)) = Read_Package(&Candidate) else {
			continue;
		};

		if Found != Name {
			continue;
		}

		if !Range.trim().is_empty() && !Satisfies(&Version, Range) {
			continue;
		}

		let Better = match &Best {
			None => true,

			Some((Seen, Chosen)) => {
				match Compare_Version(&Version, Seen) {
					std::cmp::Ordering::Greater => true,

					std::cmp::Ordering::Equal => {
						Candidate.as_path() < Chosen.as_path()
					},

					_ => false,
				}
			},
		};

		if Better {
			Best = Some((Version, Candidate));
		}
	}

	Best
}

/// Whether an exact upstream pin (not a range) was requested.
fn Exact_Pin(Requested: &str) -> bool {
	matches!(Requested.trim().chars().next(), Some(Char) if Char.is_ascii_digit())
		&& !Requested.contains('*')
		&& !Requested.contains(' ')
}

/// Split a semver into numeric core parts and an optional prerelease.
fn Version_Parts(Version: &str) -> (Vec<u64>, Option<String>) {
	let Version = Version.trim().trim_start_matches('v');

	let (Core, Pre) = match Version.split_once('-') {
		Some((Core, Pre)) => (Core, Some(Pre.to_string())),

		None => (Version, None),
	};

	(
		Core.split('.')
			.map(|Each| {
				Each.parse::<u64>().unwrap_or_else(|_| {
					Each.chars()
						.take_while(|C| C.is_ascii_digit())
						.collect::<String>()
						.parse()
						.unwrap_or(0)
				})
			})
			.collect(),
		Pre,
	)
}

/// Semver ordering with a release above its prereleases.
fn Compare_Version(A: &str, B: &str) -> std::cmp::Ordering {
	let (Parts_A, Pre_A) = Version_Parts(A);

	let (Parts_B, Pre_B) = Version_Parts(B);

	for Index in 0..3 {
		let Left = Parts_A.get(Index).copied().unwrap_or(0);

		let Right = Parts_B.get(Index).copied().unwrap_or(0);

		match Left.cmp(&Right) {
			std::cmp::Ordering::Equal => {},

			Other => return Other,
		}
	}

	match (Pre_A, Pre_B) {
		(None, None) => std::cmp::Ordering::Equal,

		(None, Some(_)) => std::cmp::Ordering::Greater,

		(Some(_), None) => std::cmp::Ordering::Less,

		(Some(Left), Some(Right)) => Left.cmp(&Right),
	}
}

/// Whether `Version` satisfies the simple npm ranges the test-only packages
/// use (`^`, `~`, comparison operators, exact and `*`).
fn Satisfies(Version: &str, Range: &str) -> bool {
	Range.split("||").any(|Alternative| {
		let Alternative = Alternative.trim();

		if Alternative.is_empty()
			|| Alternative == "*"
			|| Alternative == "latest"
		{
			return true;
		}

		Alternative.split_whitespace().all(|Part| Satisfies_Part(Version, Part))
	})
}

fn Satisfies_Part(Version: &str, Part: &str) -> bool {
	if Part.is_empty() || Part == "*" || Part == "latest" {
		return true;
	}

	for (Operator, Prefix) in [
		(">=", ">="),
		("<=", "<="),
		(">", ">"),
		("<", "<"),
		("^", "^"),
		("~", "~"),
		("=", "="),
	] {
		if let Some(Target) = Part.strip_prefix(Prefix) {
			return Compare(Version, Target, Operator);
		}
	}

	Compare(Version, Part, "=")
}

fn Compare(Version: &str, Target: &str, Operator: &str) -> bool {
	let Order = Compare_Version(Version, Target);

	match Operator {
		">=" => Order.is_ge(),

		"<=" => Order.is_le(),

		">" => Order.is_gt(),

		"<" => Order.is_lt(),

		"=" => Order.is_eq(),

		"^" => {
			if !Order.is_ge() {
				return false;
			}

			let (Target_Parts, _) = Version_Parts(Target);

			let (Version_Parts, _) = Version_Parts(Version);

			let Major = Target_Parts.first().copied().unwrap_or(0);

			let Minor = Target_Parts.get(1).copied().unwrap_or(0);

			if Major > 0 {
				Version_Parts.first().copied().unwrap_or(0) == Major
			} else if Minor > 0 {
				Version_Parts.first().copied().unwrap_or(0) == 0
					&& Version_Parts.get(1).copied().unwrap_or(0) == Minor
			} else {
				Version_Parts.first().copied().unwrap_or(0) == 0
					&& Version_Parts.get(1).copied().unwrap_or(0) == 0
					&& Version_Parts.get(2).copied().unwrap_or(0)
						== Target_Parts.get(2).copied().unwrap_or(0)
			}
		},

		"~" => {
			if !Order.is_ge() {
				return false;
			}

			let (Target_Parts, _) = Version_Parts(Target);

			let (Version_Parts, _) = Version_Parts(Version);

			Version_Parts.first().copied().unwrap_or(0)
				== Target_Parts.first().copied().unwrap_or(0)
				&& Version_Parts.get(1).copied().unwrap_or(0)
					== Target_Parts.get(1).copied().unwrap_or(0)
		},

		_ => false,
	}
}
