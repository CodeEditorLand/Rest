//! # Test::Stage::Runtime: stage test-only packages and read-only source fixtures
//!
//! ## Contract
//!
//! - `Fixtures`: the curated upstream `src/` files and directories that the
//!   Node lane's compiled tests open relative to their real module path or to
//!   the fixture root's sibling `src/` tree. Only these paths are copied; the
//!   rest of the upstream `src/` tree is never staged.
//! - `Packages`: the upstream test-only runtime packages and the manifest
//!   modules that need each one when it is unavailable. `@vscode/diff` and
//!   `@microsoft/dev-tunnels-ssh` are staged from the workspace pnpm virtual
//!   store (`<repo>/node_modules/.pnpm`, or `LandTestPnpmStore`) with their
//!   runtime dependency closure; `asar` and `@anthropic-ai/claude-agent-sdk`
//!   are reported unavailable when absent. `jschardet` is staged at the
//!   upstream `3.1.4` pin so the Node lane can override the newer product
//!   `4.1.0` copy for encoding tests.
//! - `Fn(<Target>, <Upstream>, <Store>) -> anyhow::Result<Report>`: removes
//!   stale test-only outputs (`<Target>/src`, `<Target>/test-runtime`,
//!   `<Target>/test-runtime.json`), copies every selected fixture below
//!   `<Target>/src/<relative>`, copies every available package and its closure
//!   into `<Target>/test-runtime/node_modules/<name>`, and writes
//!   `<Target>/test-runtime.json` (schema 1): `{schema, generator,
//!   fixtures:{root, files}, modules:{root, entries, packages},
//!   unavailable:{module: reason}}`. Returns the report; writes nothing into
//!   `<Target>/out` or `<Target>/node_modules`.
//! - `Maybe_Fn(<Enabled>, <Target>, <Upstream>, <Store>)`: returns `Ok(None)`
//!   without reading or writing any path when `<Enabled>` is false, so the
//!   default-off path performs no staging work (mechanism: early return before
//!   any filesystem access).
//! - `MUST` refuse an unsafe relative fixture path (absolute, drive/colon,
//!   backslash, empty/`.`/`..` segment, NUL, or outside `vs/`) and a missing
//!   curated fixture source as `Err`.
//! - `MUST` be idempotent: a second run with the same inputs removes the
//!   previous test-only outputs and writes byte-identical JSON.
//!
//! ## Limits
//!
//! - The fixture list is curated from the pinned upstream tests; a fixture read
//!   from a path not listed here is not staged. A missing listed fixture fails
//!   the stage instead of silently omitting it.
//! - Package availability is decided from the local pnpm virtual store only; no
//!   network install is attempted. A staged version that differs from an exact
//!   upstream pin is recorded in `packages[].drift`/`note` (for example
//!   `@vscode/diff` 0.0.2-0 vs the upstream 0.0.2-184 pin).
//! - This leaf writes siblings of `out/` under `<Target>`; the Node lane must
//!   consume `test-runtime.json` to merge `src/` over its upstream source
//!   fallback and to expose `test-runtime/node_modules` entries. Product
//!   packaging selects named paths and never copies these siblings.
//!
//! Because: tests compiled into `<Target>/out` resolve sibling `src/` fixtures
//! from their real path and import packages from `node_modules`, while the
//! product tree must stay free of test-only modules.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

/// Schema version of `<Target>/test-runtime.json`.
pub const Schema:u32 = 1;

/// Generator recorded in `<Target>/test-runtime.json`.
pub const Generator:&str = "Rest Test::Stage";

/// Sibling directory holding the staged `src/` fixture overlay.
pub const Fixtures_Dir:&str = "src";

/// Sibling directory holding test-only package modules.
pub const Modules_Dir:&str = "test-runtime/node_modules";

/// Sibling JSON describing the runtime companion.
pub const Manifest_File:&str = "test-runtime.json";

/// One curated read-only upstream source fixture.
pub struct Fixture {
	/// Path relative to the upstream `src/` root and to `<Target>/src`.
	pub Path:&'static str,

	/// Copy the whole directory recursively when true, else the single file.
	pub Directory:bool,
}

/// The upstream source fixtures the Node lane's tests read.
pub const Fixtures:&[Fixture] = &[
	Fixture { Directory:false, Path:"vs/code/browser/workbench/callback.html" },
	Fixture { Directory:true, Path:"vs/editor/test/node/diffing/fixtures" },
	Fixture {
		Directory:true,

		Path:"vs/platform/agentHost/test/node/test-cases",
	},
	Fixture {
		Directory:true,

		Path:"vs/workbench/contrib/editTelemetry/test/node/data",
	},
	Fixture {
		Directory:false,

		Path:"vs/workbench/contrib/webview/browser/pre/index.html",
	},
	Fixture {
		Directory:false,

		Path:"vs/workbench/contrib/webview/browser/pre/service-worker.js",
	},
];

/// One upstream test-only package and the modules that need it.
pub struct Package {
	/// Upstream package name.
	pub Name:&'static str,

	/// Upstream requested version/range, for reporting drift.
	pub Requested:&'static str,

	/// Manifest modules that cannot load without this package.
	pub Modules:&'static [&'static str],
}

/// The upstream test-only packages considered by the stage.
pub const Packages:&[Package] = &[
	Package {
		Modules:&[
			"vs/editor/test/common/services/editorWebWorker.test",
			"vs/editor/test/node/diffing/fixtures.test",
		],

		Name:"@vscode/diff",

		Requested:"0.0.2-184",
	},
	Package {
		Modules:&[
			"vs/platform/agentHost/test/node/tunnelAgentHostService.test",
		],

		Name:"@microsoft/dev-tunnels-ssh",

		Requested:"^3.12.22",
	},
	Package {
		Modules:&["vs/code/test/node/bootstrapESM.test"],

		Name:"asar",

		Requested:"^3.0.3",
	},
	Package {
		Modules:&[
			"vs/platform/agentHost/test/node/claudeServerToolMcpServer.test",
		],

		Name:"@anthropic-ai/claude-agent-sdk",

		Requested:"0.3.341",
	},
	Package {
		Modules:&[
			"vs/workbench/services/textfile/test/node/encoding/encoding.test",
		],

		Name:"jschardet",

		Requested:"3.1.4",
	},
];

/// One package's staging outcome.
#[derive(Clone, Debug)]
pub struct Package_Status {
	/// Upstream package name.
	pub Name:String,

	/// Upstream requested version/range.
	pub Requested:&'static str,

	/// Staged version, when available.
	pub Version:Option<String>,

	/// Whether the package was staged from the pnpm store.
	pub Available:bool,

	/// Whether an exact upstream pin differs from the staged version.
	pub Drift:bool,

	/// Human-readable reason/note for drift or unavailability.
	pub Note:Option<String>,
}

/// What one runtime staging pass produced.
pub struct Report {
	/// Every staged fixture file, relative to `<Target>/src`, sorted.
	pub Fixtures:Vec<String>,

	/// Every staged package name (direct and transitive), sorted.
	pub Modules:Vec<String>,

	/// Staging outcome for each considered package, in `Packages` order.
	pub Packages:Vec<Package_Status>,

	/// Manifest module id -> reason it cannot load without an unavailable
	/// test-only package.
	pub Unavailable:BTreeMap<String, String>,
}

/// Resolve the default pnpm virtual store from the upstream Editor root.
///
/// `Dependency` is `<repo>/Dependency/Microsoft/Dependency/Editor`, so four
/// parent steps reach the repository root. `LandTestPnpmStore` overrides it.
pub fn Store(Dependency:&str) -> String {
	if let Some(Override) = std::env::var("LandTestPnpmStore")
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
	Enabled:bool,

	Target:&str,

	Upstream:&str,

	Store:&str,
) -> anyhow::Result<Option<Report>> {
	if !Enabled {
		return Ok(None);
	}

	Fn(Target, Upstream, Store).map(Some)
}

/// Stage fixtures and test-only modules and write `<Target>/test-runtime.json`.
pub fn Fn(Target:&str, Upstream:&str, Store:&str) -> anyhow::Result<Report> {
	let Target_Path = Path::new(Target);

	if Target.trim().is_empty() {
		return Err(anyhow::anyhow!("test runtime: empty target root"));
	}

	let Source_Root = Path::new(Upstream).join("src");

	// Remove only this leaf's reserved siblings under the target tree.
	for Stale in ["src", "test-runtime"] {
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

	let Manifest_Path = Target_Path.join(Manifest_File);

	if Manifest_Path.is_file() {
		std::fs::remove_file(&Manifest_Path).map_err(|Cause| {
			anyhow::anyhow!(
				"test runtime: cannot remove stale {}: {Cause}",
				Manifest_Path.display()
			)
		})?;
	}

	let Fixture_Root = Target_Path.join(Fixtures_Dir);

	let mut Staged_Fixtures:BTreeSet<String> = BTreeSet::new();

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

					Copy_File(Entry.path(), &Fixture_Root.join(&Relative))?;

					Staged_Fixtures.insert(Relative);
				}
			},

			false => {
				if !From.is_file() {
					return Err(anyhow::anyhow!(
						"test runtime: curated fixture file missing at {}",
						From.display()
					));
				}

				Copy_File(&From, &Fixture_Root.join(Each.Path))?;

				Staged_Fixtures.insert(Each.Path.to_string());
			},
		}
	}

	let Modules_Root = Target_Path.join(Modules_Dir);

	let mut Staged_Modules:BTreeSet<String> = BTreeSet::new();

	let mut Packages_Status:Vec<Package_Status> = Vec::new();

	let mut Unavailable:BTreeMap<String, String> = BTreeMap::new();

	let Store_Path = Path::new(Store);

	for Each in Packages {
		Validate_Package_Name(Each.Name)?;

		// Prefer a version satisfying the requested range; otherwise fall back
		// to any available store version and record the drift.
		let Chosen = Find_Package(Store_Path, Each.Name, Each.Requested)
			.or_else(|| Find_Package(Store_Path, Each.Name, ""));

		match Chosen {
			Some((Version, Real)) => {
				let mut Visited:BTreeSet<PathBuf> = BTreeSet::new();

				Copy_Closure(
					Store_Path,
					&Real,
					&Modules_Root,
					&mut Staged_Modules,
					&mut Visited,
				)?;

				let Drift = Exact_Pin(Each.Requested)
					&& Each.Requested != Version.as_str();

				let Note = Drift.then(|| {
					format!(
						"staged {Version} differs from upstream pin {}",
						Each.Requested
					)
				});

				Packages_Status.push(Package_Status {
					Available:true,

					Drift,

					Name:Each.Name.to_string(),

					Note,

					Requested:Each.Requested,

					Version:Some(Version),
				});
			},

			None => {
				let Why =
					format!("not found in pnpm store {}", Store_Path.display());

				for Module in Each.Modules {
					Unavailable.insert(
						(*Module).to_string(),
						format!(
							"test-only package `{}` ({}) is not staged: {Why}",
							Each.Name, Each.Requested
						),
					);
				}

				Packages_Status.push(Package_Status {
					Available:false,

					Drift:false,

					Name:Each.Name.to_string(),

					Note:Some(Why),

					Requested:Each.Requested,

					Version:None,
				});
			},
		}
	}

	let Report = Report {
		Fixtures:Staged_Fixtures.into_iter().collect(),

		Modules:Staged_Modules.into_iter().collect(),

		Packages:Packages_Status,

		Unavailable,
	};

	let Packages_Json:Vec<serde_json::Value> = Report
		.Packages
		.iter()
		.map(|Each| {
			serde_json::json!({
				"available": Each.Available,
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
		"fixtures": {
			"files": Report.Fixtures,
			"root": Fixtures_Dir,
		},
		"generator": Generator,
		"modules": {
			"entries": Report.Modules,
			"packages": Packages_Json,
			"root": Modules_Dir,
		},
		"schema": Schema,
		"unavailable": Report.Unavailable,
	});

	std::fs::create_dir_all(Target_Path)?;

	std::fs::write(
		&Manifest_Path,
		format!("{}\n", serde_json::to_string_pretty(&Document)?),
	)
	.map_err(|Cause| {
		anyhow::anyhow!(
			"test runtime: cannot write {}: {Cause}",
			Manifest_Path.display()
		)
	})?;

	Ok(Report)
}

/// Refuse a relative fixture path that could escape `<Target>/src` or name a
/// drive/device path.
pub(super) fn Validate_Relative(Relative:&str) -> anyhow::Result<()> {
	let Segments:Vec<&str> = Relative.split('/').collect();

	if !Relative.starts_with("vs/")
		|| Relative.contains('\\')
		|| Relative.contains(':')
		|| Relative.contains('\0')
		|| Segments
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
pub(super) fn Validate_Package_Name(Name:&str) -> anyhow::Result<()> {
	let Segments:Vec<&str> = Name.split('/').collect();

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

/// Copy one file, creating its parent directories.
fn Copy_File(From:&Path, To:&Path) -> anyhow::Result<()> {
	if let Some(Parent) = To.parent() {
		std::fs::create_dir_all(Parent).map_err(|Cause| {
			anyhow::anyhow!(
				"test runtime: cannot create {}: {Cause}",
				Parent.display()
			)
		})?;
	}

	std::fs::copy(From, To).map_err(|Cause| {
		anyhow::anyhow!(
			"test runtime: cannot copy {} -> {}: {Cause}",
			From.display(),
			To.display()
		)
	})?;

	Ok(())
}

/// Copy one package directory recursively, skipping nested `node_modules` and
/// non-regular files. Package files are read-only for tests, so they are
/// hard-linked when the store and target share a volume; that avoids physically
/// duplicating large optional platform binaries while keeping the test-runtime
/// tree self-contained. Falls back to a byte copy across volumes.
fn Copy_Dir(From:&Path, To:&Path) -> anyhow::Result<()> {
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

/// Copy a package and every runtime dependency reachable from its pnpm virtual
/// store sibling links or its `dependencies` manifest, avoiding cycles.
fn Copy_Closure(
	Store:&Path,

	Real:&Path,

	Modules_Root:&Path,

	Staged:&mut BTreeSet<String>,

	Visited:&mut BTreeSet<PathBuf>,
) -> anyhow::Result<()> {
	let Canonical =
		std::fs::canonicalize(Real).unwrap_or_else(|_| Real.to_path_buf());

	if !Visited.insert(Canonical.clone()) {
		return Ok(());
	}

	let (Name, Version, Dependencies) = Read_Package(&Canonical)?;

	Validate_Package_Name(&Name)?;

	if Staged.insert(Name.clone()) {
		let Destination = Modules_Root.join(&Name);

		Copy_Dir(&Canonical, &Destination)?;
	}

	let mut Dependencies_Dirs:Vec<PathBuf> = Vec::new();

	if let Some(Virtual) = Virtual_Node_Modules(&Canonical) {
		for Each in std::fs::read_dir(&Virtual)
			.map_err(|Cause| {
				anyhow::anyhow!(
					"test runtime: cannot read {}: {Cause}",
					Virtual.display()
				)
			})?
			.flatten()
		{
			let Entry = Each.path();

			let File_Name = Each.file_name();

			let File_Name = File_Name.to_string_lossy();

			if File_Name.starts_with('.') {
				continue;
			}

			if File_Name.starts_with('@') {
				if let Ok(Children) = std::fs::read_dir(&Entry) {
					for Child in Children.flatten() {
						Push_Package_Dir(
							&Child.path(),
							&Canonical,
							&mut Dependencies_Dirs,
						);
					}
				}
			} else {
				Push_Package_Dir(&Entry, &Canonical, &mut Dependencies_Dirs);
			}
		}
	}

	// Supplement missing sibling links from the package manifest (also the
	// path used by tests with a synthetic store that has no links).
	for (Dep_Name, Range) in Dependencies {
		let Already = Dependencies_Dirs.iter().any(|Each| {
			Read_Package(Each)
				.map(|(Found, ..)| Found == Dep_Name)
				.unwrap_or(false)
		});

		if Already {
			continue;
		}

		if let Some((_Version, Found)) = Find_Package(Store, &Dep_Name, &Range)
		{
			Dependencies_Dirs.push(Found);
		}
	}

	let _ = Version;

	for Each in Dependencies_Dirs {
		Copy_Closure(Store, &Each, Modules_Root, Staged, Visited)?;
	}

	Ok(())
}

/// Push a resolved package directory if it is a package and not the current
/// one.
fn Push_Package_Dir(Candidate:&Path, Current:&Path, Into:&mut Vec<PathBuf>) {
	let Ok(Real) = std::fs::canonicalize(Candidate) else {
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
fn Virtual_Node_Modules(Real:&Path) -> Option<PathBuf> {
	let mut Current = Real.parent()?;

	loop {
		if Current.file_name()? == "node_modules" {
			return Some(Current.to_path_buf());
		}

		Current = Current.parent()?;
	}
}

/// Read a package's name, version and dependency ranges.
fn Read_Package(
	Directory:&Path,
) -> anyhow::Result<(String, String, Vec<(String, String)>)> {
	let Path = Directory.join("package.json");

	let Text = std::fs::read_to_string(&Path).map_err(|Cause| {
		anyhow::anyhow!(
			"test runtime: cannot read package manifest {}: {Cause}",
			Path.display()
		)
	})?;

	let Json:serde_json::Value =
		serde_json::from_str(&Text).map_err(|Cause| {
			anyhow::anyhow!(
				"test runtime: invalid package manifest {}: {Cause}",
				Path.display()
			)
		})?;

	let Name = Json["name"]
		.as_str()
		.ok_or_else(|| {
			anyhow::anyhow!(
				"test runtime: package manifest has no name: {}",
				Path.display()
			)
		})?
		.to_string();

	let Version = Json["version"].as_str().unwrap_or("").to_string();

	let Dependencies = Json["dependencies"]
		.as_object()
		.map(|Map| {
			Map.iter()
				.filter_map(|(Key, Value)| {
					Value.as_str().map(|Range| (Key.clone(), Range.to_string()))
				})
				.collect()
		})
		.unwrap_or_default();

	Ok((Name, Version, Dependencies))
}

/// Find the best store version of `Name` satisfying `Range`, returning
/// `(version, real directory)`.
///
/// pnpm 12 hashes long virtual-store directory names (for example
/// `@anthropic-ai+claude-agent-_db72462d...`), so the directory name is not a
/// reliable package-name prefix. Every candidate directory is checked through
/// its `node_modules/<Name>/package.json` name/version instead.
pub(super) fn Find_Package(
	Store:&Path,

	Name:&str,

	Range:&str,
) -> Option<(String, PathBuf)> {
	if !Store.is_dir() {
		return None;
	}

	let mut Best:Option<(String, PathBuf)> = None;

	for Each in std::fs::read_dir(Store).ok()?.flatten() {
		let Candidate = Each.path().join("node_modules").join(Name);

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

			Some((Seen, _)) => Compare_Version(&Version, Seen).is_gt(),
		};

		if Better {
			Best = Some((Version, Candidate));
		}
	}

	Best
}

/// Whether an exact upstream pin (not a range) was requested.
fn Exact_Pin(Requested:&str) -> bool {
	let First = Requested.trim().chars().next();

	matches!(First, Some(Char) if Char.is_ascii_digit())
		&& !Requested.contains('*')
		&& !Requested.contains(' ')
}

/// Split a semver into numeric core parts and an optional prerelease.
fn Version_Parts(Version:&str) -> (Vec<u64>, Option<String>) {
	let Version = Version.trim().trim_start_matches('v');

	let (Core, Pre) = match Version.split_once('-') {
		Some((Core, Pre)) => (Core, Some(Pre.to_string())),

		None => (Version, None),
	};

	let Parts = Core
		.split('.')
		.map(|Each| {
			Each.parse::<u64>().unwrap_or_else(|_| {
				Each.chars()
					.take_while(|C| C.is_ascii_digit())
					.collect::<String>()
					.parse()
					.unwrap_or(0)
			})
		})
		.collect();

	(Parts, Pre)
}

/// Semver ordering with a release above its prereleases.
fn Compare_Version(A:&str, B:&str) -> std::cmp::Ordering {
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
fn Satisfies(Version:&str, Range:&str) -> bool {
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

fn Satisfies_Part(Version:&str, Part:&str) -> bool {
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

fn Compare(Version:&str, Target:&str, Operator:&str) -> bool {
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

			let Patch = Target_Parts.get(2).copied().unwrap_or(0);

			if Major > 0 {
				Version_Parts.first().copied().unwrap_or(0) == Major
			} else if Minor > 0 {
				Version_Parts.first().copied().unwrap_or(0) == 0
					&& Version_Parts.get(1).copied().unwrap_or(0) == Minor
			} else {
				Version_Parts.first().copied().unwrap_or(0) == 0
					&& Version_Parts.get(1).copied().unwrap_or(0) == 0
					&& Version_Parts.get(2).copied().unwrap_or(0) == Patch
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
