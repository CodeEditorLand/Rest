//! # Bundler::Cache: content-addressed skip cache for Rolldown bundles
//!
//! ## Contract
//!
//! - `Base_Identity(Options) -> Option<String>`: SHA-256 over the bundle
//!   schema, the normalized entry paths and entry names, every bundler option
//!   and define, the raw output destination and the Rolldown identity. Computed
//!   before `Options` is consumed by `Bundler::new`; `None` when the Rolldown
//!   source tree cannot be read, so the bundle runs uncached instead of keying
//!   on a partial identity.
//! - `Identity(Base, CWD, Out_Directory, File) -> String`: mixes Rolldown's
//!   normalized working directory, output directory and output file into the
//!   base identity. Any change to the entry list, entry names, options,
//!   defines, output layout, Rolldown sources/lockfile or Rest's bundler
//!   sources changes the identity digest and therefore the manager slot.
//! - `Session::Of(Identity, CWD, Out_Root) -> Option<Session>`: resolves the
//!   shared Rest cache context (`Context::For_Target(CWD)`) and opens one
//!   bundle session; `None` when the cache gate is off.
//! - `Session::Begin() -> Decision`: reads the manager record for this identity
//!   and its content-addressed archive object. `Hit` when the archive decodes
//!   for this identity, every recorded source dependency still has its recorded
//!   SHA-256, and every recorded output file under `Out_Root` still has its
//!   recorded SHA-256. `Restore(Files)` when the identity and dependency
//!   closure match but an output is missing or altered and the archive
//!   verifies. `Rebuild(Reason)` otherwise, naming the first failing check.
//! - `Session::Restore(Files) -> Result<(), String>`: writes each verified
//!   output through `Hosted::File::Writes::WriteChangedBytes` (parent directories
//!   created, atomic sibling rename, unchanged files untouched).
//! - `Session::Finish(Files, Dependencies)`: sorts and deduplicates the emitted
//!   outputs and the verified dependency closure, encodes the canonical archive
//!   (magic, identity, closure, output list, files) and stores it through
//!   `Build::Cache::Store_Bundle` (content-addressed object, manager record,
//!   shared collection). An unsafe relative output path skips recording.
//! - `Dependencies(Bundler, CWD) -> Vec<(String, String)>`: SHA-256 of every
//!   file Rolldown watched for the build (module sources, tsconfig files, `new
//!   URL()` assets) plus every `package.json` found on the ancestor chain of
//!   each watched file up to `CWD` (or the filesystem root), so resolver inputs
//!   that are not modules are verified too.
//! - `Stats() -> Stats` / `Report()`: per-bundle consumer diagnostics layered
//!   on the shared Rest Build Cache: local atomic counters for hits, restores
//!   and rebuild reasons (`Missing`, `Stale`, `Corrupt`, `Source_Changed`,
//!   `Archive_Corrupt`, `Archive_Invalid`, `Store_Failed`). Generic decisions
//!   are also recorded in the one aggregate `Hosted::Cache::Metrics::Shared()`
//!   (`Hit`, `Repair`, `Miss`, `Write`, and `Observe_Corrupt` for corrupt
//!   record or archive reasons) so `Performance::Metrics` observes bundle cache
//!   work. `Report` prints one summary line when the cache gate is on;
//!   per-decision trace lines print when `LAND_REACTOR_REST_CACHE_TRACE=1`.
//! - `MUST` never change the bytes Rolldown writes: a miss runs the existing
//!   `Bundler::write` path and records what it wrote; a hit or restore writes
//!   only bytes from a verified archive whose digests match the recorded
//!   outputs, through write-if-changed.
//! - `MUST` never fail a build because cache I/O failed: unreadable, corrupt,
//!   stale or unwritable cache state degrades to a rebuild.
//!
//! ## Limits
//!
//! - Identity covers the entry paths, not their bytes; entry bytes and every
//!   imported module are covered by the recorded dependency closure. The
//!   closure is sound for edits (changing a file requires changing a recorded
//!   file, which changes its digest), but a resolver input outside the recorded
//!   closure (for example a retargeted `node_modules` symlink whose old real
//!   path still exists) is not observed; the cache records only the inputs
//!   Rolldown reports and the adjacent `package.json` manifests.
//! - Only the shared Rest cache directory (`LAND_REACTOR_REST_CACHE` or
//!   `<Hosted::Cache::Shared::Root>/rest-build-cache`, the main checkout's
//!   `Target/build-reactor/rest-build-cache` for linked worktrees) is used;
//!   records live in its `rest-bundle` namespace and archives in its `objects/`
//!   directory under the shared manager lock and collection limits.
//! - The cache is skipped when Rolldown would clean the output directory
//!   (`clean_dir`), when the cache gate is disabled, or when an emitted
//!   filename is not a safe relative path.
//! - Archive decoding rejects a wrong identity, non-canonical digests, unsafe
//!   or duplicate paths, a file set that differs from the recorded outputs, a
//!   file whose digest differs from the recorded output digest, or trailing
//!   bytes; every rejection rebuilds.

/// Bundle archive magic and format version; bump when the encoding changes.
const MAGIC: &[u8] = b"land-rest-bundle-archive/1\0";

/// Magic of the file section inside a bundle archive.
const FILES_MAGIC: &[u8] = b"land-rest-bundle-files/1\0";

/// Identity schema tag mixed into every bundle identity.
const SCHEMA: &str = "land-rest-bundle/2";

/// Semantic bundler generator tag folded into the Rolldown identity; bump when
/// bundler behavior changes outside the hashed Rest sources (never on an
/// unrelated package-version bump).
const GENERATOR: &str = "rest-bundler/1";

/// Maximum dependencies or outputs in one archive.
const MAX_ENTRIES: usize = 100_000;

/// Why a bundle was not served from the cache.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Reason {
	/// No record exists for this identity (cold build or changed identity).
	Missing,

	/// The slot holds a record for another producer or schema.
	Stale,

	/// The record envelope or payload is unreadable or mismatched.
	Corrupt,

	/// A recorded source dependency is missing or its bytes changed.
	Source_Changed(String),

	/// The archive object is missing or does not hash to its recorded digest.
	Archive_Corrupt,

	/// The archive object is malformed, mismatched or has foreign files.
	Archive_Invalid,
}

impl Reason {
	/// Short tab-free label for traces and counters.
	fn Label(&self) -> &'static str {
		match self {
			Self::Missing => "missing",

			Self::Stale => "stale",

			Self::Corrupt => "corrupt",

			Self::Source_Changed(_) => "source-changed",

			Self::Archive_Corrupt => "archive-corrupt",

			Self::Archive_Invalid => "archive-invalid",
		}
	}

	/// Label plus the changed path when one is known.
	fn Detail(&self) -> String {
		match self {
			Self::Source_Changed(Path) => {
				format!("{}: {Path}", self.Label())
			},

			Other => Other.Label().to_string(),
		}
	}
}

/// What one `Session::Begin` decided before running Rolldown.
#[derive(Debug)]
pub(crate) enum Decision {
	/// Every recorded dependency and output verifies; nothing to write.
	Hit,

	/// The identity and dependency closure verify; write these output files.
	Restore(Vec<(String, Vec<u8>)>),

	/// Run Rolldown; `Reason` names the first failing check.
	Rebuild(Reason),
}

/// One bundle cache session for a resolved identity and output root.
pub(crate) struct Session {
	Context: Rest_Cache::Context,

	Identity: String,

	Out_Root: PathBuf,
}

impl Session {
	/// Open a bundle session for `Identity` and `Out_Root`; `None` when the
	/// cache gate is off.
	pub(crate) fn Of(
		Identity: &str,

		CWD: &Path,

		Out_Root: &Path,
	) -> Option<Self> {
		if !Hosted::Cache::Enabled::Fn() {
			return None;
		}

		let Context = Rest_Cache::Context::For_Target(CWD)?;

		Some(Self {
			Context,

			Identity: Identity.to_string(),

			Out_Root: Hosted::Cache::Clean::Fn(Out_Root),
		})
	}

	/// Explicit session for tests and callers that own the cache context.
	#[cfg(test)]
	pub(crate) fn With(
		Context: Rest_Cache::Context,

		Identity: &str,

		Out_Root: &Path,
	) -> Self {
		Self {
			Context,

			Identity: Identity.to_string(),

			Out_Root: Hosted::Cache::Clean::Fn(Out_Root),
		}
	}

	/// Decide hit, restore or rebuild for this session's identity and outputs.
	pub(crate) fn Begin(&self) -> Decision {
		let (Output, Used, Manager_Key) =
			match Rest_Cache::Load_Bundle(&self.Context, &self.Identity) {
				Rest_Cache::Bundle_Load::Missing => {
					return self.Rebuild(Reason::Missing);
				},

				Rest_Cache::Bundle_Load::Stale => {
					return self.Rebuild(Reason::Stale);
				},

				Rest_Cache::Bundle_Load::Corrupt => {
					return self.Rebuild(Reason::Corrupt);
				},

				Rest_Cache::Bundle_Load::Found {
					Output,

					Used,

					Manager_Key,
				} => (Output, Used, Manager_Key),
			};

		let Some(Bytes) =
			Rest_Cache::Read_Bundle_Object(&self.Context, &Output)
		else {
			return self.Rebuild(Reason::Archive_Corrupt);
		};

		let Some(Archive) = Archive::Decode(&Bytes, &self.Identity) else {
			return self.Rebuild(Reason::Archive_Invalid);
		};

		for (Path, Digest) in &Archive.Dependencies {
			let Matches = Hosted::Digest::Stream::Read(Path::new(Path))
				.map(|(SHA256, _)| SHA256 == *Digest)
				.unwrap_or(false);

			if !Matches {
				return self.Rebuild(Reason::Source_Changed(Path.clone()));
			}
		}

		let Outputs_Match = Archive.Outputs.iter().all(|(Relative, Digest)| {
			Hosted::Digest::Stream::Read(&self.Out_Root.join(Relative))
				.map(|(SHA256, _)| SHA256 == *Digest)
				.unwrap_or(false)
		});

		Rest_Cache::Refresh_Bundle(&self.Context, &Manager_Key, Used);

		if Outputs_Match {
			self.Hit();

			Decision::Hit
		} else {
			self.Restored();

			Decision::Restore(Archive.Files)
		}
	}

	/// Write the verified archive outputs through write-if-changed.
	pub(crate) fn Restore(
		&self,

		Files: &[(String, Vec<u8>)],
	) -> Result<(), String> {
		for (Relative, Bytes) in Files {
			if !Tree_Archive::Safe_Relative(Relative) {
				return Err(format!("unsafe bundle output path: {Relative}"));
			}

			let At = self.Out_Root.join(Relative);

			Hosted::File::Writes::WriteChangedBytes::Fn(&At, Bytes)
				.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

			let _ = Hosted::Scan::Cache::Invalidate_Any(&At);
		}

		Ok(())
	}

	/// Record the freshly written outputs and their verified dependency
	/// closure. Cache I/O failures never fail the build.
	pub(crate) fn Finish(
		&self,

		Files: &[(String, Vec<u8>)],

		Dependencies: Vec<(String, String)>,
	) {
		let mut Sorted: Vec<(String, Vec<u8>)> = Files.to_vec();

		Sorted.sort_by(|Left, Right| Left.0.cmp(&Right.0));

		Sorted.dedup_by(|Left, Right| Left.0 == Right.0);

		if Sorted.is_empty() {
			self.Trace("skip: no outputs");

			return;
		}

		if Sorted
			.iter()
			.any(|(Relative, _)| !Tree_Archive::Safe_Relative(Relative))
		{
			self.Trace("skip: unsafe output path");

			return;
		}

		let Outputs: Vec<(String, String)> = Sorted
			.iter()
			.map(|(Relative, Bytes)| {
				(Relative.clone(), Rest_Cache::Digest(Bytes))
			})
			.collect();

		let mut Dependencies = Dependencies;

		Dependencies.sort_by(|Left, Right| Left.0.cmp(&Right.0));

		Dependencies.dedup_by(|Left, Right| Left.0 == Right.0);

		if Dependencies.iter().any(|(Path, Digest)| {
			Path.is_empty()
				|| Path.contains('\0')
				|| !Hosted::Digest::Is_Canonical::Fn(Digest)
		}) {
			self.Trace("skip: unreadable dependency");

			return;
		}

		let Archive =
			Archive::Encode(&self.Identity, &Dependencies, &Outputs, &Sorted);

		if Rest_Cache::Store_Bundle(&self.Context, &self.Identity, &Archive) {
			Global_Counters().Stored.fetch_add(1, Ordering::Relaxed);

			Hosted::Cache::Metrics::Shared().Write();

			self.Trace("stored");
		} else {
			Global_Counters().Store_Failed.fetch_add(1, Ordering::Relaxed);

			self.Trace("store-failed");
		}
	}

	/// Count and trace one hit.
	fn Hit(&self) {
		Global_Counters().Hits.fetch_add(1, Ordering::Relaxed);

		Hosted::Cache::Metrics::Shared().Hit();

		self.Trace("hit");
	}

	/// Count and trace one restore.
	fn Restored(&self) {
		Global_Counters().Restores.fetch_add(1, Ordering::Relaxed);

		Hosted::Cache::Metrics::Shared().Repair();

		self.Trace("restore");
	}

	/// Count and trace one rebuild decision.
	fn Rebuild(&self, Reason: Reason) -> Decision {
		let Counters = Global_Counters();

		match &Reason {
			Reason::Missing => {
				Counters.Missing.fetch_add(1, Ordering::Relaxed);
			},

			Reason::Stale => {
				Counters.Stale.fetch_add(1, Ordering::Relaxed);
			},

			Reason::Corrupt => {
				Counters.Corrupt.fetch_add(1, Ordering::Relaxed);
			},

			Reason::Source_Changed(_) => {
				Counters.Source_Changed.fetch_add(1, Ordering::Relaxed);
			},

			Reason::Archive_Corrupt => {
				Counters.Archive_Corrupt.fetch_add(1, Ordering::Relaxed);
			},

			Reason::Archive_Invalid => {
				Counters.Archive_Invalid.fetch_add(1, Ordering::Relaxed);
			},
		}

		Hosted::Cache::Metrics::Shared().Miss();

		if matches!(
			Reason,
			Reason::Corrupt | Reason::Archive_Corrupt | Reason::Archive_Invalid
		) {
			Hosted::Cache::Metrics::Shared().Observe_Corrupt();
		}

		self.Trace(&format!("rebuild ({})", Reason.Detail()));

		Decision::Rebuild(Reason)
	}

	/// Print one decision line when tracing is on.
	fn Trace(&self, What: &str) {
		if !Trace_Enabled() {
			return;
		}

		Hosted::BestEffort_Stderr!(
			"[land-reactor-build] rest-bundle-cache {What}: {}\n",
			self.Identity
		);
	}
}

/// SHA-256 over the bundle schema, entries, options, defines, raw output
/// destination and Rolldown identity.
pub(crate) fn Base_Identity(Options: &Options) -> Option<String> {
	let mut Material: Vec<u8> = Vec::new();

	Field(&mut Material, "schema", SCHEMA);

	for (Index, Entry) in Options.Entries.iter().enumerate() {
		Field(
			&mut Material,
			"entry",
			&Spatial::Path::Slash::Fn(&Entry.to_string_lossy()),
		);

		Field(
			&mut Material,
			"entry-name",
			Options
				.EntryNames
				.get(Index)
				.and_then(|Each| Each.as_deref())
				.unwrap_or(""),
		);
	}

	Field(
		&mut Material,
		"cwd",
		&Options
			.CWD
			.as_ref()
			.map(|Each| Spatial::Path::Slash::Fn(&Each.to_string_lossy()))
			.unwrap_or_default(),
	);

	Field(
		&mut Material,
		"out-dir",
		&Options
			.OutDir
			.as_ref()
			.map(|Each| Spatial::Path::Slash::Fn(&Each.to_string_lossy()))
			.unwrap_or_default(),
	);

	Field(
		&mut Material,
		"out-file",
		&Options
			.OutFile
			.as_ref()
			.map(|Each| Spatial::Path::Slash::Fn(&Each.to_string_lossy()))
			.unwrap_or_default(),
	);

	Field(&mut Material, "format", &format!("{:?}", Options.Format));

	Field(&mut Material, "platform", &format!("{:?}", Options.Platform));

	Field(&mut Material, "target", Options.Target.as_deref().unwrap_or(""));

	Field(&mut Material, "minify", if Options.Minify { "1" } else { "0" });

	Field(
		&mut Material,
		"treeshake",
		if Options.TreeShaking { "1" } else { "0" },
	);

	for Pattern in &Options.External {
		Field(&mut Material, "external", Pattern);
	}

	Field(
		&mut Material,
		"external-bare",
		if Options.ExternalBare { "1" } else { "0" },
	);

	Field(&mut Material, "sourcemap", &format!("{:?}", Options.SourceMap));

	for (Key, Value) in &Options.Alias {
		Field(&mut Material, "alias-key", Key);

		Field(&mut Material, "alias-value", Value);
	}

	Field(
		&mut Material,
		"entry-filenames",
		Options.EntryFileNames.as_deref().unwrap_or(""),
	);

	for (Key, Value) in &Options.Define {
		Field(&mut Material, "define-key", Key);

		Field(&mut Material, "define-value", Value);
	}

	for (Extension, Kind) in &Options.ModuleTypes {
		Field(&mut Material, "module-type", Extension);

		Field(&mut Material, "module-kind", &format!("{Kind:?}"));
	}

	Field(&mut Material, "banner", Options.Banner.as_deref().unwrap_or(""));

	Field(
		&mut Material,
		"keep-names",
		if Options.KeepNames { "1" } else { "0" },
	);

	Field(
		&mut Material,
		"code-splitting",
		match Options.CodeSplitting {
			Some(true) => "true",

			Some(false) => "false",

			None => "default",
		},
	);

	Field(
		&mut Material,
		"preserve-modules",
		if Options.PreserveModules { "1" } else { "0" },
	);

	Field(
		&mut Material,
		"preserve-modules-root",
		Options.PreserveModulesRoot.as_deref().unwrap_or(""),
	);

	Field(&mut Material, "rolldown", Rolldown_Identity()?);

	Some(Rest_Cache::Digest(&Material))
}

/// Mix Rolldown's normalized working directory, output directory and output
/// file into the base identity.
pub(crate) fn Identity(
	Base: &str,

	CWD: &Path,

	Out_Directory: &str,

	File: Option<&str>,
) -> String {
	let mut Material: Vec<u8> = Vec::new();

	Field(&mut Material, "base", Base);

	Field(
		&mut Material,
		"normalized-cwd",
		&Spatial::Path::Slash::Fn(&CWD.to_string_lossy()),
	);

	Field(&mut Material, "normalized-out-dir", Out_Directory);

	Field(&mut Material, "normalized-file", File.unwrap_or(""));

	Rest_Cache::Digest(&Material)
}

/// SHA-256 of every file Rolldown watched for the build plus every
/// `package.json` on each watched file's ancestor chain.
pub(crate) fn Dependencies(
	Bundler: &Bundler,

	CWD: &Path,
) -> Vec<(String, String)> {
	let Root = Hosted::Cache::Clean::Fn(CWD);

	let mut Paths: BBTreeSet<String> = BBTreeSet::new();

	for File in Bundler.watch_files().files() {
		Paths.insert(File.to_string());
	}

	let mut Manifests: BBTreeSet<String> = BBTreeSet::new();

	for Watched in &Paths {
		let mut Current = Path::new(Watched).parent();

		while let Some(Directory) = Current {
			let Manifest = Directory.join("package.json");

			if Manifest.is_file() {
				if let Some(Text) = Manifest.to_str() {
					Manifests.insert(Text.to_string());
				}
			}

			if Hosted::Cache::Clean::Fn(Directory) == Root {
				break;
			}

			Current = Directory.parent();
		}
	}

	Paths.extend(Manifests);

	Paths
		.into_iter()
		.map(|Path| {
			let Digest = Hosted::Digest::Stream::Read(Path::new(&Path))
				.map(|(SHA256, _)| SHA256)
				.unwrap_or_default();

			(Path, Digest)
		})
		.collect()
}

/// Process-local bundle cache counters.
#[derive(Default)]
struct Counters {
	Hits: AtomicU64,

	Restores: AtomicU64,

	Missing: AtomicU64,

	Stale: AtomicU64,

	Corrupt: AtomicU64,

	Source_Changed: AtomicU64,

	Archive_Corrupt: AtomicU64,

	Archive_Invalid: AtomicU64,

	Stored: AtomicU64,

	Store_Failed: AtomicU64,
}

/// Process-wide bundle cache counters.
fn Global_Counters() -> &'static Counters {
	static GLOBAL: OnceLock<Counters> = OnceLock::new();

	GLOBAL.get_or_init(Counters::default)
}

/// One point-in-time copy of the bundle cache counters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Stats {
	/// Bundles served without running Rolldown because every output verified.
	pub(crate) Hits: u64,

	/// Bundles whose outputs were restored from a verified archive.
	pub(crate) Restores: u64,

	/// Bundles rebuilt with Rolldown (sum of the reason counters below).
	pub(crate) Misses: u64,

	/// No record existed for the bundle identity.
	pub(crate) Missing: u64,

	/// The slot held a record for another producer or schema.
	pub(crate) Stale: u64,

	/// The record envelope or payload was unreadable.
	pub(crate) Corrupt: u64,

	/// A recorded source dependency was missing or changed.
	pub(crate) Source_Changed: u64,

	/// The archive object was missing or failed its digest check.
	pub(crate) Archive_Corrupt: u64,

	/// The archive was malformed or its file set was foreign.
	pub(crate) Archive_Invalid: u64,

	/// Bundles whose archive and record were stored.
	pub(crate) Stored: u64,

	/// Bundles whose archive or record could not be stored.
	pub(crate) Store_Failed: u64,
}

/// Copy the process counters without blocking other bundles.
pub(crate) fn Stats() -> Stats {
	let Counters = Global_Counters();

	let Missing = Counters.Missing.load(Ordering::Relaxed);

	let Stale = Counters.Stale.load(Ordering::Relaxed);

	let Corrupt = Counters.Corrupt.load(Ordering::Relaxed);

	let Source_Changed = Counters.Source_Changed.load(Ordering::Relaxed);

	let Archive_Corrupt = Counters.Archive_Corrupt.load(Ordering::Relaxed);

	let Archive_Invalid = Counters.Archive_Invalid.load(Ordering::Relaxed);

	Stats {
		Hits: Counters.Hits.load(Ordering::Relaxed),

		Restores: Counters.Restores.load(Ordering::Relaxed),

		Misses: Missing
			.saturating_add(Stale)
			.saturating_add(Corrupt)
			.saturating_add(Source_Changed)
			.saturating_add(Archive_Corrupt)
			.saturating_add(Archive_Invalid),

		Missing,

		Stale,

		Corrupt,

		Source_Changed,

		Archive_Corrupt,

		Archive_Invalid,

		Stored: Counters.Stored.load(Ordering::Relaxed),

		Store_Failed: Counters.Store_Failed.load(Ordering::Relaxed),
	}
}

/// Print one process summary line when the cache gate is on.
pub(crate) fn Report() {
	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Totals = Stats();

	Hosted::BestEffort_Stderr!(
		"[land-reactor-build] rest-bundle-cache hits={} restores={} misses={} \
		 (missing={} stale={} corrupt={} source_changed={} archive_corrupt={} \
		 archive_invalid={}) stored={} store_failed={}\n",
		Totals.Hits,
		Totals.Restores,
		Totals.Misses,
		Totals.Missing,
		Totals.Stale,
		Totals.Corrupt,
		Totals.Source_Changed,
		Totals.Archive_Corrupt,
		Totals.Archive_Invalid,
		Totals.Stored,
		Totals.Store_Failed,
	);
}

/// Whether per-decision bundle cache tracing is on.
fn Trace_Enabled() -> bool {
	Hosted::Cache::Layout::Limits(Hosted::Cache::Layout::Kind::Rest_Build).Trace
}

/// Append one labelled length-prefixed field to an identity material.
fn Field(Material: &mut Vec<u8>, Label: &str, Value: &str) {
	Material.extend_from_slice(&(Label.len() as u64).to_le_bytes());

	Material.extend_from_slice(Label.as_bytes());

	Material.extend_from_slice(&(Value.len() as u64).to_le_bytes());

	Material.extend_from_slice(Value.as_bytes());
}

/// The Rolldown identity: semantic bundler generator tag, workspace
/// `Cargo.lock`, the Rolldown manifest and core/option sources and the Rest
/// bundler sources. The Rest package version is not part of the identity, so a
/// package-version bump alone keeps warm bundles.
fn Rolldown_Identity() -> Option<&'static str> {
	static CACHED: OnceLock<Option<String>> = OnceLock::new();

	CACHED
		.get_or_init(|| {
			let Workspace = std::env::current_dir()
				.ok()
				.and_then(|CWD| Hosted::File::Reads::Workspace_Root::Fn(&CWD));

			let Lock = Workspace
				.as_deref()
				.and_then(|Root| {
					Hosted::Digest::Stream::Read(&Root.join("Cargo.lock")).ok()
				})
				.map(|(SHA256, _)| SHA256)
				.unwrap_or_else(|| String::from("-"));

			let Rolldown = match Workspace.as_deref() {
				Some(Root) => {
					let Base = Root
						.join("Dependency")
						.join("Rolldown")
						.join("Dependency")
						.join("Rolldown")
						.join("crates");

					let Manifest = Hosted::Digest::Stream::Read(
						&Base.join("rolldown").join("Cargo.toml"),
					)
					.map(|(SHA256, _)| SHA256)
					.unwrap_or_else(|_| String::from("-"));

					let Core =
						Tree_Archive::Tag(&Base.join("rolldown").join("src"))
							.ok()?;

					let Options = Tree_Archive::Tag(
						&Base
							.join("rolldown_common")
							.join("src")
							.join("inner_bundler_options"),
					)
					.ok()?;

					format!("manifest={Manifest};core={Core};options={Options}")
				},

				None => String::from("-"),
			};

			let Rest = format!(
				"run={};cache={};options={};build={};new={};tree-archive={}",
				Rest_Cache::Digest(include_bytes!("Run.rs")),
				Rest_Cache::Digest(include_bytes!("Cache.rs")),
				Rest_Cache::Digest(include_bytes!("Options.rs")),
				Rest_Cache::Digest(include_bytes!("Build.rs")),
				Rest_Cache::Digest(include_bytes!("Options/New.rs")),
				Rest_Cache::Digest(include_bytes!(
					"../Extension/Tree_Archive.rs"
				)),
			);

			Some(format!(
				"{GENERATOR};lock={Lock};rolldown={Rolldown};rest={Rest}"
			))
		})
		.as_deref()
}

/// One decoded bundle archive: verified dependency closure, output digests and
/// output bytes.
struct Archive {
	Dependencies: Vec<(String, String)>,

	Outputs: Vec<(String, String)>,

	Files: Vec<(String, Vec<u8>)>,
}

impl Archive {
	/// Encode one canonical archive.
	fn Encode(
		Identity: &str,

		Dependencies: &[(String, String)],

		Outputs: &[(String, String)],

		Files: &[(String, Vec<u8>)],
	) -> Vec<u8> {
		let mut Out = Vec::new();

		Out.extend_from_slice(MAGIC);

		Put_Text(&mut Out, Identity);

		Out.extend_from_slice(&(Dependencies.len() as u32).to_le_bytes());

		for (Path, Digest) in Dependencies {
			Put_Text(&mut Out, Path);

			Put_Text(&mut Out, Digest);
		}

		Out.extend_from_slice(&(Outputs.len() as u32).to_le_bytes());

		for (Relative, Digest) in Outputs {
			Put_Text(&mut Out, Relative);

			Put_Text(&mut Out, Digest);
		}

		Out.extend_from_slice(&Tree_Archive::Encode(FILES_MAGIC, Files));

		Out
	}

	/// Decode one archive for `Identity`, rejecting every malformed or
	/// mismatched field.
	fn Decode(Bytes: &[u8], Identity: &str) -> Option<Self> {
		if !Bytes.starts_with(MAGIC) {
			return None;
		}

		let mut At = MAGIC.len();

		if Take_Text(Bytes, &mut At, 4096)? != Identity {
			return None;
		}

		let Dependencies = Take_Pairs(Bytes, &mut At)?;

		let Outputs = Take_Pairs(Bytes, &mut At)?;

		if Outputs.is_empty() {
			return None;
		}

		for (Path, Digest) in &Dependencies {
			if Path.is_empty()
				|| Path.contains('\0')
				|| !Hosted::Digest::Is_Canonical::Fn(Digest)
			{
				return None;
			}
		}

		for (Relative, Digest) in &Outputs {
			if !Tree_Archive::Safe_Relative(Relative)
				|| !Hosted::Digest::Is_Canonical::Fn(Digest)
			{
				return None;
			}
		}

		let Files = Tree_Archive::Decode(FILES_MAGIC, &Bytes[At..])?;

		if Files.len() != Outputs.len() {
			return None;
		}

		let Expected: BBTreeMap<&str, &str> = Outputs
			.iter()
			.map(|(Relative, Digest)| (Relative.as_str(), Digest.as_str()))
			.collect();

		if Expected.len() != Outputs.len() {
			return None;
		}

		for (Relative, Data) in &Files {
			let Digest = Expected.get(Relative.as_str())?;

			if Rest_Cache::Digest(Data) != *Digest {
				return None;
			}
		}

		drop(Expected);

		Some(Self { Dependencies, Outputs, Files })
	}
}

/// Append one little-endian `u32` length followed by UTF-8 text.
fn Put_Text(Out: &mut Vec<u8>, Text: &str) {
	Out.extend_from_slice(&(Text.len() as u32).to_le_bytes());

	Out.extend_from_slice(Text.as_bytes());
}

/// Read one length-prefixed UTF-8 text bounded by `Max`.
fn Take_Text(Bytes: &[u8], At: &mut usize, Max: usize) -> Option<String> {
	let Length = Take_U32(Bytes, At)? as usize;

	if Length == 0 || Length > Max {
		return None;
	}

	let End = (*At).checked_add(Length)?;

	let Text = std::str::from_utf8(Bytes.get(*At..End)?).ok()?.to_string();

	*At = End;

	Some(Text)
}

/// Read a count-prefixed list of `(key, value)` text pairs.
fn Take_Pairs(Bytes: &[u8], At: &mut usize) -> Option<Vec<(String, String)>> {
	let Count = Take_U32(Bytes, At)? as usize;

	if Count > MAX_ENTRIES {
		return None;
	}

	let mut Out = Vec::with_capacity(Count);

	for _ in 0..Count {
		let Key = Take_Text(Bytes, At, 4096)?;

		let Value = Take_Text(Bytes, At, 128)?;

		Out.push((Key, Value));
	}

	Some(Out)
}

/// Read one little-endian `u32`, advancing `At`.
fn Take_U32(Bytes: &[u8], At: &mut usize) -> Option<u32> {
	let End = (*At).checked_add(4)?;

	let Slice = Bytes.get(*At..End)?;

	*At = End;

	Some(u32::from_le_bytes([Slice[0], Slice[1], Slice[2], Slice[3]]))
}

#[cfg(test)]
mod Tests {
	include!("Cache/Tests.rs");
}

use std::{
	path::{Path, PathBuf},
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering},
	},
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use rolldown::Bundler;

use crate::{
	Compiler::BuildCache::Cache as Rest_Cache,
	Extension::Tree_Archive,
};
use super::Options::BundlerOptionsRow as Options;
