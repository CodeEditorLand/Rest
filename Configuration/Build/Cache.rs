//! # Build::Cache: content-addressed skip cache for the build script's TypeScript compiles
//!
//! ## Contract
//!
//! - `Enabled() -> bool`: true by default; disabled only when
//!   `LAND_REACTOR_BUILD` is `0`, `false`, `off`, `no` or `disabled`. When
//!   disabled the build never reads or writes the cache and `Compile::Fn` keeps
//!   its existing parse/transform/codegen/write path.
//! - `Session::Of(File, Out, Format, Source) -> Option<Session>`: with the gate
//!   on, resolve the process context and key one compile by the normalized
//!   output path, the generator identity (format version, `Compile.rs` source
//!   digest, crate version, best-effort `Cargo.lock` and `Syntactic` TypeScript
//!   source digests), the effective module format, the source path/extension
//!   and the exact source bytes. `None` when the gate is off, `OUT_DIR` is
//!   absent or the output path cannot be keyed.
//! - `Session::Begin() -> Decision`: read the manifest; when the row for this
//!   output records this input digest and the existing output file's SHA-256
//!   equals the recorded output digest, `Hit` (skip compile and write); when
//!   the input digest matches but the output is missing or altered, `Restore`
//!   the verified content-addressed object bytes when present, else `Compile`
//!   to repair; otherwise a miss that compiles.
//! - `Session::Restore(Bytes)` / `Session::Finish(Code)`: write the output
//!   atomically (sibling temp file then rename, creating parents); `Finish`
//!   also stores the object blob and records the row under the per-cache lock,
//!   then collects stale rows, orphan objects and stale temp files.
//! - `Context::For_Target(Target) -> Option<Context>`: resolve the same cache
//!   directory, limits and process counters for a caller that owns an output
//!   tree instead of the build script's `OUT_DIR` (`None` when the gate is off
//!   or the current directory cannot be read).
//! - `Tree_Session::Of(Context, Namespace, Out, Input) ->
//!   Option<Tree_Session>`: key a whole output tree under `<Namespace>/<Out
//!   relative to Target>`; `Begin(Current_Output_Digest)` applies the same
//!   hit/restore/miss decision as `Session::Begin` except that the caller
//!   computes the digest of the expected output files, and `Finish(Archive)`
//!   records a verified tree object without writing an output file itself.
//!   Extension compilation uses the `extension-tree` namespace and runtime
//!   package placement uses the `extension-packages` namespace.
//! - `MUST` never fail a build because cache I/O failed: an unreadable,
//!   malformed or unwritable manifest or object degrades to a miss/compile and
//!   the existing output write still runs. Output write failures still
//!   propagate.
//! - `MUST` bound cache growth: after recording a miss, under the per-cache
//!   lock, collection removes rows whose object and output are both gone,
//!   evicts rows older than `LAND_REACTOR_REST_CACHE_MAX_AGE_SECS` (default 30
//!   days) or beyond `LAND_REACTOR_REST_CACHE_MAX_ENTRIES` (default 4096) or
//!   beyond `LAND_REACTOR_REST_CACHE_MAX_BYTES` (default 512 MiB of referenced
//!   object files), oldest-used first, removes orphan object files no row
//!   references once older than the temp grace, and removes stale temp files
//!   older than `LAND_REACTOR_REST_CACHE_TEMP_GRACE_SECS` (default 300 s). `0`
//!   disables the matching entry/age/size cap; the just-recorded row is never
//!   evicted. Collection only edits the manifest, this cache's own objects and
//!   temp files; it never deletes an output file.
//! - `MUST` serialize manifest commits and last-used refreshes with
//!   `<dir>/.land-rest-cache.lock`, held only around cache work; contention
//!   waits `LAND_REACTOR_REST_CACHE_LOCK_MS` (default 2000 ms) then skips
//!   recording while the output is still written; a lock older than
//!   `LAND_REACTOR_REST_CACHE_LOCK_STALE_MS` (default 300000 ms) may be stolen.
//!   Hits read the atomically replaced manifest without the lock and refresh
//!   their row's last-used time at most once per
//!   `LAND_REACTOR_REST_CACHE_REFRESH_SECS` (default 300 s) under a
//!   non-blocking lock attempt.
//! - Counters `Hits`, `Misses`, `Repairs` (a row matched this input digest but
//!   its output was missing or altered) and `Pruned` (`Evicted` rows plus
//!   `Temps` and orphan `Objects` removed) live in fixed-size atomics and are
//!   readable through `Counters::Snapshot`. `LAND_REACTOR_REST_CACHE_TRACE=1`
//!   prints one `[land-reactor-build] rest-build-cache ...` line per decision
//!   and per non-empty collection to stderr; `Report()` prints one summary line
//!   when the gate is on.
//!
//! ## Limits
//!
//! - The build script's `Compile::Fn` caches single output files. Extension
//!   compilation and CommonJS conversion use `Tree_Session` for a whole final
//!   `.js` tree when `Extension::Compile` opts in under the same gate
//!   (`extension-tree` namespace), and `Extension::Packages` uses it for the
//!   placed runtime package file tree (`extension-packages` namespace): the
//!   resolved closure's source files, names, aliases, exclusions and generator
//!   identity key the archive, and only files the placement copies are
//!   restored. Tree archives are stored in the same `objects/` directory under
//!   their own content digest and bounded by the same collection limits.
//!   Artifact placement and extension manifest derivation remain external
//!   side-effect stages and never use this cache.
//! - The cache directory is `LAND_REACTOR_REST_CACHE` (absolute, or relative to
//!   the workspace root) or
//!   `<workspace>/Target/build-reactor/rest-build-cache`; the workspace root is
//!   the nearest ancestor `Cargo.toml` with a `[workspace]` table. Manifest
//!   rows are keyed by output path relative to `OUT_DIR` (absolute only when
//!   outside it), so a new `OUT_DIR` can restore verified objects without
//!   recompiling.
//! - Cache layout: `manifest.tsv` maps output path to input digest, output
//!   digest and last-used Unix seconds (four TSV columns);
//!   `objects/<digest>.js` stores verified output bytes or a caller-owned tree
//!   archive; `<dir>/.land-rest-cache.lock` is the lock. Unknown files in the
//!   cache directory and objects directory are left untouched.
//! - The generator fingerprint is best effort: `Compile.rs` content, crate
//!   version and format tags are always included; `Cargo.lock` and the
//!   `Substrate/Syntactic/Source/TypeScript` tree are included when they exist
//!   beside the workspace. An external OXC change without a lockfile change is
//!   not observed; bump `FORMAT` or `GENERATOR` when codegen changes outside
//!   `Compile.rs`.
//! - The lock is advisory (`create_new` plus mtime-based stale detection); a
//!   process paused longer than the stale threshold can lose its lock, so
//!   commits stay best effort and temp files younger than the grace period are
//!   never pruned. A concurrent writer's just-written object is protected from
//!   orphan collection by the same grace period.

/// Manifest/key format version. Bump it when the key or manifest semantics
/// change.
const FORMAT:&str = "land-rest-build-cache/1";

/// Compile pipeline version tag; bump alongside `Compile.rs` changes that the
/// embedded source digest does not cover.
const GENERATOR:&str = "rest-build-compile/1";

/// The manifest header line.
const HEADER:&str = "# land-rest-build-cache manifest v1\n";

/// Manifest file name inside the cache directory.
const MANIFEST:&str = "manifest.tsv";

/// Content-addressed object directory inside the cache directory.
const OBJECTS:&str = "objects";

/// Lock file inside the cache directory, held only around cache work.
const LOCK_FILE:&str = ".land-rest-cache.lock";

/// Prefix of sibling temp files written by this cache (manifest, objects and
/// cached output writes).
const TEMP_PREFIX:&str = ".land-rest-tmp-";

/// Default bounded wait for the cache lock before skipping a record.
const DEFAULT_LOCK_WAIT_MS:u64 = 2_000;

/// Default age after which a lock left by a crashed process may be stolen.
const DEFAULT_LOCK_STALE_MS:u64 = 300_000;

/// Default age after which a leftover temp file or orphan object may be
/// removed.
const DEFAULT_TEMP_GRACE_SECS:u64 = 300;

/// Default minimum interval between last-used refreshes of one hit row.
const DEFAULT_REFRESH_SECS:u64 = 300;

/// Default maximum number of manifest rows kept (`0` disables the cap).
const DEFAULT_MAX_ENTRIES:usize = 4_096;

/// Default age after which a manifest row is evicted (`0` disables the cap).
const DEFAULT_MAX_AGE_SECS:u64 = 30 * 24 * 60 * 60;

/// Default maximum total size of referenced object files (`0` disables it).
const DEFAULT_MAX_BYTES:u64 = 512 * 1024 * 1024;

/// Bounded lock wait and cache-growth limits for one cache context.
#[derive(Clone, Copy, Debug)]
struct Limits {
	/// Longest wait for the cache lock before a commit is skipped.
	Lock_Wait:std::time::Duration,

	/// Age after which an existing lock file may be stolen.
	Lock_Stale:std::time::Duration,

	/// Age after which a leftover temp file or orphan object may be removed.
	Temp_Grace:std::time::Duration,

	/// Minimum interval between last-used refreshes of one hit row.
	Refresh:std::time::Duration,

	/// Maximum number of manifest rows kept; `0` means unbounded.
	Max_Entries:usize,

	/// Maximum row age; `None` means no age eviction.
	Max_Age:Option<std::time::Duration>,

	/// Maximum total size of referenced object files; `None` is unbounded.
	Max_Bytes:Option<u64>,

	/// Whether per-decision and collection traces print to stderr.
	Trace:bool,
}

impl Default for Limits {
	fn default() -> Self {
		Self {
			Lock_Wait:std::time::Duration::from_millis(DEFAULT_LOCK_WAIT_MS),

			Lock_Stale:std::time::Duration::from_millis(DEFAULT_LOCK_STALE_MS),

			Temp_Grace:std::time::Duration::from_secs(DEFAULT_TEMP_GRACE_SECS),

			Refresh:std::time::Duration::from_secs(DEFAULT_REFRESH_SECS),

			Max_Entries:DEFAULT_MAX_ENTRIES,

			Max_Age:Some(std::time::Duration::from_secs(DEFAULT_MAX_AGE_SECS)),

			Max_Bytes:Some(DEFAULT_MAX_BYTES),

			Trace:false,
		}
	}
}

impl Limits {
	/// Read the cache knobs from the environment; malformed values keep the
	/// default and zero disables the entry/age/size caps.
	fn From_Env() -> Self {
		let mut Out = Self::default();

		if let Some(Value) = Env_U64("LAND_REACTOR_REST_CACHE_LOCK_MS") {
			Out.Lock_Wait = std::time::Duration::from_millis(Value);
		}

		if let Some(Value) = Env_U64("LAND_REACTOR_REST_CACHE_LOCK_STALE_MS") {
			Out.Lock_Stale = std::time::Duration::from_millis(Value);
		}

		if let Some(Value) = Env_U64("LAND_REACTOR_REST_CACHE_TEMP_GRACE_SECS")
		{
			Out.Temp_Grace = std::time::Duration::from_secs(Value);
		}

		if let Some(Value) = Env_U64("LAND_REACTOR_REST_CACHE_REFRESH_SECS") {
			Out.Refresh = std::time::Duration::from_secs(Value);
		}

		if let Some(Value) = Env_U64("LAND_REACTOR_REST_CACHE_MAX_ENTRIES") {
			Out.Max_Entries = Value as usize;
		}

		if let Some(Value) = Env_U64("LAND_REACTOR_REST_CACHE_MAX_AGE_SECS") {
			Out.Max_Age =
				(Value > 0).then(|| std::time::Duration::from_secs(Value));
		}

		if let Some(Value) = Env_U64("LAND_REACTOR_REST_CACHE_MAX_BYTES") {
			Out.Max_Bytes = (Value > 0).then_some(Value);
		}

		Out.Trace = std::env::var("LAND_REACTOR_REST_CACHE_TRACE")
			.ok()
			.map(|Value| Value.trim() == "1")
			.unwrap_or(false);

		Out
	}
}

/// Parse one unsigned environment knob; unset or malformed is `None`.
fn Env_U64(Name:&str) -> Option<u64> {
	std::env::var(Name).ok()?.trim().parse::<u64>().ok()
}

/// Whether the reactor build cache is enabled for this process.
pub(crate) fn Enabled() -> bool {
	!std::env::var("LAND_REACTOR_BUILD").ok().is_some_and(|Value| {
		matches!(
			Value.trim().to_ascii_lowercase().as_str(),
			"0" | "false" | "off" | "no" | "disabled"
		)
	})
}

/// Print one rest-build-cache decision or collection summary when tracing is
/// on.
pub(crate) fn Trace(Context:&Context, What:&str) {
	if Context.Limits.Trace {
		eprintln!("[land-reactor-build] rest-build-cache {What}");
	}
}

/// Where the cache lives, which output root rows are relative to, and how the
/// counters are shared.
#[derive(Clone)]
pub(crate) struct Context {
	/// Cache directory holding `manifest.tsv`, `objects/` and the lock file.
	Dir:PathBuf,

	/// Build-script output root (`OUT_DIR`): manifest keys are relative to it
	/// and rows are checked against outputs beneath it.
	Target:PathBuf,

	/// Lock wait and cache-growth limits for this context.
	Limits:Limits,

	/// Hit/miss/repair/prune counters shared by every compile in this context.
	Counters:Arc<Counters>,
}

impl Context {
	/// Resolve the process cache context; `None` when the gate is off or the
	/// build-script environment (`OUT_DIR`) is absent.
	pub(crate) fn Global() -> Option<Context> {
		static GLOBAL:OnceLock<Option<Context>> = OnceLock::new();

		GLOBAL.get_or_init(Context::Resolve).clone()
	}

	/// Resolve the cache context from the environment and current directory.
	fn Resolve() -> Option<Context> {
		if !Enabled() {
			return None;
		}

		let Cwd = std::env::current_dir().ok()?;

		let Workspace = Workspace_Root(&Cwd).unwrap_or(Cwd);

		let Target = PathBuf::from(std::env::var_os("OUT_DIR")?);

		Some(Self {
			Dir:Self::Dir_Of(&Workspace),

			Target,

			Limits:Limits::From_Env(),

			Counters:Global_Counters(),
		})
	}

	/// Resolve a context for a caller that owns its output root (extension
	/// compilation) instead of the build script's `OUT_DIR`; `None` when the
	/// gate is off.
	pub(crate) fn For_Target(Target:&Path) -> Option<Context> {
		if !Enabled() {
			return None;
		}

		let Cwd = std::env::current_dir().ok()?;

		let Workspace = Workspace_Root(&Cwd).unwrap_or(Cwd);

		Some(Self {
			Dir:Self::Dir_Of(&Workspace),

			Target:Target.to_path_buf(),

			Limits:Limits::From_Env(),

			Counters:Global_Counters(),
		})
	}

	/// The cache directory for one workspace: `LAND_REACTOR_REST_CACHE`
	/// (absolute, or relative to the workspace) or the default under
	/// `<workspace>/Target/build-reactor/rest-build-cache`.
	fn Dir_Of(Workspace:&Path) -> PathBuf {
		match std::env::var("LAND_REACTOR_REST_CACHE") {
			Ok(Explicit) if !Explicit.trim().is_empty() => {
				let Given = PathBuf::from(Explicit.trim());

				if Given.is_absolute() { Given } else { Workspace.join(Given) }
			},

			_ => {
				Workspace
					.join("Target")
					.join("build-reactor")
					.join("rest-build-cache")
			},
		}
	}

	/// One point-in-time copy of this context's counters.
	pub(crate) fn Stats(&self) -> Stats { self.Counters.Snapshot() }

	/// Explicit context for tests and callers that own the directories.
	pub(crate) fn Explicit(Dir:&Path, Target:&Path) -> Self {
		Self {
			Dir:Dir.to_path_buf(),

			Target:Target.to_path_buf(),

			Limits:Limits::default(),

			Counters:Arc::new(Counters::default()),
		}
	}
}

/// Process-wide counters used by contexts resolved from the environment.
fn Global_Counters() -> Arc<Counters> {
	static GLOBAL:OnceLock<Arc<Counters>> = OnceLock::new();

	GLOBAL.get_or_init(|| Arc::new(Counters::default())).clone()
}

/// Fixed-size process counters: bounded memory regardless of cache size.
#[derive(Default)]
pub(crate) struct Counters {
	Hits:AtomicU64,

	Misses:AtomicU64,

	Repairs:AtomicU64,

	Evicted:AtomicU64,

	Temps:AtomicU64,

	Objects:AtomicU64,
}

/// One point-in-time copy of the counters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Stats {
	/// Compiles served from a verified manifest row without compiling or
	/// writing.
	pub(crate) Hits:u64,

	/// Compiles that ran the OXC pipeline because no row matched this input
	/// digest.
	pub(crate) Misses:u64,

	/// Compiles whose row matched the input digest but whose output was
	/// missing or altered, repaired from a verified object or recompiled.
	pub(crate) Repairs:u64,

	/// Rows evicted by collection plus orphan objects and temp files removed.
	pub(crate) Pruned:u64,

	/// Manifest rows removed by collection (dead, aged or over a cap).
	pub(crate) Evicted:u64,

	/// Leftover temp files removed by collection.
	pub(crate) Temps:u64,

	/// Orphan object files removed by collection.
	pub(crate) Objects:u64,
}

impl Counters {
	/// Record one verified hit.
	fn Hit(&self) { self.Hits.fetch_add(1, Ordering::Relaxed); }

	/// Record one miss and whether it restored a missing or altered output.
	fn Miss(&self, Repair:bool) {
		if Repair {
			self.Repairs.fetch_add(1, Ordering::Relaxed);
		} else {
			self.Misses.fetch_add(1, Ordering::Relaxed);
		}
	}

	/// Record rows, orphan objects and temporary files removed by collection.
	fn Pruned(&self, Evicted:u64, Temps:u64, Objects:u64) {
		self.Evicted.fetch_add(Evicted, Ordering::Relaxed);

		self.Temps.fetch_add(Temps, Ordering::Relaxed);

		self.Objects.fetch_add(Objects, Ordering::Relaxed);
	}

	/// Copy every counter without blocking other compiles.
	pub(crate) fn Snapshot(&self) -> Stats {
		let Evicted = self.Evicted.load(Ordering::Relaxed);

		let Temps = self.Temps.load(Ordering::Relaxed);

		let Objects = self.Objects.load(Ordering::Relaxed);

		Stats {
			Hits:self.Hits.load(Ordering::Relaxed),

			Misses:self.Misses.load(Ordering::Relaxed),

			Repairs:self.Repairs.load(Ordering::Relaxed),

			Pruned:Evicted.saturating_add(Temps).saturating_add(Objects),

			Evicted,

			Temps,

			Objects,
		}
	}
}

/// Print one process summary line to stderr when the gate is on. Uses the
/// process counters directly so a runtime caller without `OUT_DIR` (extension
/// compilation) still reports.
pub(crate) fn Report() {
	if !Enabled() {
		return;
	}

	let Totals = Global_Counters().Snapshot();

	eprintln!(
		"[land-reactor-build] rest-build-cache hits={} misses={} repairs={} \
		 pruned={} (evicted={} temps={} objects={})",
		Totals.Hits,
		Totals.Misses,
		Totals.Repairs,
		Totals.Pruned,
		Totals.Evicted,
		Totals.Temps,
		Totals.Objects,
	);
}

/// Seconds since the Unix epoch; `0` when the clock is before it.
fn Now_Secs() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Age| Age.as_secs())
		.unwrap_or(0)
}

/// The nearest ancestor of `Start` whose `Cargo.toml` declares a workspace.
pub(crate) fn Workspace_Root(Start:&Path) -> Option<PathBuf> {
	let mut Current = Some(Start);

	while let Some(Dir) = Current {
		if let Ok(Text) = std::fs::read_to_string(Dir.join("Cargo.toml")) {
			if Text.lines().any(|Line| Line.trim() == "[workspace]") {
				return Some(Dir.to_path_buf());
			}
		}

		Current = Dir.parent();
	}

	None
}

/// One output's key: normalized output path plus the digest of every input
/// factor.
#[derive(Clone)]
struct Key {
	/// Manifest key: output path relative to `OUT_DIR`, or absolute outside
	/// it.
	Path:String,

	/// Digest of generator identity, module format, source path and bytes.
	Input:String,
}

/// One manifest row: the input digest that produced `Output` at this path and
/// when the row was last written or used (Unix seconds).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
	Input:String,

	Output:String,

	Used:u64,
}

/// What one `Session::Begin` decided before doing any compilation.
#[derive(Debug)]
pub(crate) enum Decision {
	/// The row matches this input digest and the existing output verifies.
	Hit,

	/// The row matches and the object verified; write these bytes to the
	/// output path.
	Restore(Vec<u8>),

	/// No verified output: run the compile pipeline and finish through the
	/// cache.
	Compile,
}

/// One cached compile: the process context, the key of this source and the
/// output path it writes.
pub(crate) struct Session {
	Context:Context,

	Key:Key,

	Out:PathBuf,
}

impl Session {
	/// Open the cache session for one build-script compile; `None` when the
	/// gate is off or the compile cannot be keyed.
	pub(crate) fn Of(
		File:&Path,

		Out:&Path,

		Format:Option<&str>,

		Source:&[u8],
	) -> Option<Self> {
		let Context = Context::Global()?;

		Self::With(&Context, File, Out, Format, Source)
	}

	/// `Of` against an explicit context; the testable core without env reads.
	pub(crate) fn With(
		Context:&Context,

		File:&Path,

		Out:&Path,

		Format:Option<&str>,

		Source:&[u8],
	) -> Option<Self> {
		let Key = Key_Of(Context, Source, File, Out, Format)?;

		Some(Self { Context:Context.clone(), Key, Out:Out.to_path_buf() })
	}

	/// Decide hit, restore or compile for this session's key and output.
	pub(crate) fn Begin(&self) -> Decision {
		Begin_At(&self.Context, &self.Key, &self.Out)
	}

	/// Write verified object bytes to the output path atomically.
	pub(crate) fn Restore(&self, Bytes:&[u8]) -> std::io::Result<()> {
		Write_Atomic(&self.Out, Bytes)
	}

	/// Write the freshly compiled output atomically and record it in the
	/// cache. Output write errors propagate; cache I/O errors never do.
	pub(crate) fn Finish(&self, Code:&[u8]) -> std::io::Result<()> {
		Write_Atomic(&self.Out, Code)?;

		Record(&self.Context, &self.Key, Code);

		Ok(())
	}
}

/// One cached output tree: the process context and the manifest key its
/// archive is recorded under. The caller owns the tree's file format, its
/// expected output list and the digest of the bytes currently on disk.
#[derive(Clone)]
pub(crate) struct Tree_Session {
	Context:Context,

	Key:Key,
}

impl Tree_Session {
	/// Open a tree session under `<Namespace>/<Out relative to Target>`;
	/// `None` when `Out` cannot be keyed or `Input` is not a SHA-256 digest.
	pub(crate) fn Of(
		Context:&Context,

		Namespace:&str,

		Out:&Path,

		Input:&str,
	) -> Option<Self> {
		if !Is_Digest(Input) {
			return None;
		}

		let Relative = Key_Path(Out, &Context.Target)?;

		let Path = format!("{Namespace}/{Relative}");

		if !Valid_Path(&Path) {
			return None;
		}

		Some(Self {
			Context:Context.clone(),

			Key:Key { Path, Input:Input.to_string() },
		})
	}

	/// Decide hit, restore or compile from this tree's key and the digest of
	/// the expected outputs currently on disk (`None` when any is missing).
	pub(crate) fn Begin(&self, Current:Option<&str>) -> Decision {
		Begin_Tree(&self.Context, &self.Key, Current)
	}

	/// Record a verified tree archive (the caller already wrote its files).
	pub(crate) fn Finish(&self, Archive:&[u8]) {
		Record(&self.Context, &self.Key, Archive);
	}
}

/// The generator identity: format tag, compile-pipeline tag, crate version,
/// the digest of `Compile.rs` and best-effort digests of the workspace
/// `Cargo.lock` and `Syntactic` TypeScript sources. Computed once per process.
fn Generator_Tag() -> &'static str {
	static CACHED:OnceLock<String> = OnceLock::new();

	CACHED
		.get_or_init(|| {
			let Compiler = Hash::Digest(include_str!("Compile.rs").as_bytes());

			let Workspace = std::env::current_dir()
				.ok()
				.and_then(|Cwd| Workspace_Root(&Cwd));

			let Lock = Workspace
				.as_deref()
				.and_then(|Root| std::fs::read(Root.join("Cargo.lock")).ok())
				.map(|Bytes| Hash::Digest(&Bytes))
				.unwrap_or_else(|| String::from("-"));

			let Syntactic = Workspace
				.as_deref()
				.map(Syntactic_Tag)
				.unwrap_or_else(|| String::from("-"));

			format!(
				"{FORMAT}\0{GENERATOR}\0{}\0compile={Compiler}\0lock={Lock}\0syntactic={Syntactic}",

				env!("CARGO_PKG_VERSION"),
			)
		})
		.as_str()
}

/// Best-effort digest of `Substrate/Syntactic/Source/TypeScript` under
/// `Workspace`; `-` when that tree is absent or empty.
fn Syntactic_Tag(Workspace:&Path) -> String {
	let Root = Workspace
		.join("Substrate")
		.join("Syntactic")
		.join("Source")
		.join("TypeScript");

	let mut Files = Vec::new();

	Collect_Sources(&Root, &Root, &mut Files);

	Files.sort();

	let mut Material = Vec::new();

	for Rel in &Files {
		let Ok(Bytes) = std::fs::read(Root.join(Rel)) else {
			continue;
		};

		Material.extend_from_slice(Rel.as_bytes());

		Material.push(0);

		Material.extend_from_slice(Hash::Digest(&Bytes).as_bytes());

		Material.push(b'\n');
	}

	if Material.is_empty() {
		String::from("-")
	} else {
		Hash::Digest(&Material)
	}
}

/// Collect `.rs` paths relative to `Root`, skipping `Test`/`Tests` trees.
fn Collect_Sources(Root:&Path, Dir:&Path, Out:&mut Vec<String>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Name = Entry.file_name();

		let Name = Name.to_string_lossy();

		if Path.is_dir() {
			if Name == "Test" || Name == "Tests" {
				continue;
			}

			Collect_Sources(Root, &Path, Out);
		} else if Name.ends_with(".rs") {
			if let Ok(Rel) = Path.strip_prefix(Root) {
				Out.push(Rel.to_string_lossy().replace('\\', "/"));
			}
		}
	}
}

/// The key of one compile: the output's normalized key path and the digest of
/// generator identity, effective module format, source path and source bytes.
fn Key_Of(
	Context:&Context,

	Source:&[u8],

	File:&Path,

	Out:&Path,

	Format:Option<&str>,
) -> Option<Key> {
	let Path = Key_Path(Out, &Context.Target)?;

	// The effective module option `Compile::Fn` applies: only `esm` and `cjs`
	// select a module format; every other spelling preserves syntax.
	let Module = match Format {
		Some("esm") => "esm",

		Some("cjs") => "cjs",

		_ => "preserve",
	};

	let Name = File.to_string_lossy().replace('\\', "/");

	let Tag = Generator_Tag();

	let mut Material = Vec::with_capacity(
		Source.len() + Tag.len() + Name.len() + Path.len() + 128,
	);

	Material.extend_from_slice(b"land-rest-build-cache-key/1\0");

	Material.extend_from_slice(Tag.as_bytes());

	Material.push(0);

	Material.extend_from_slice(Module.as_bytes());

	Material.push(0);

	Material.extend_from_slice(Name.as_bytes());

	Material.push(0);

	Material.extend_from_slice(&(Source.len() as u64).to_be_bytes());

	Material.extend_from_slice(Source);

	Some(Key { Path, Input:Hash::Digest(&Material) })
}

/// Normalize `Out` to a manifest key: relative to `Target` (forward slashes)
/// when beneath it, otherwise the cleaned absolute path.
fn Key_Path(Out:&Path, Target:&Path) -> Option<String> {
	let Cleaned = Clean(Out);

	let Root = Clean(Target);

	let Shown = Cleaned
		.strip_prefix(&Root)
		.ok()
		.filter(|Rel| !Rel.as_os_str().is_empty())
		.map(Path::to_path_buf)
		.unwrap_or(Cleaned);

	let Text = Shown.to_string_lossy().replace('\\', "/");

	if Text.is_empty()
		|| Text.contains('\t')
		|| Text.contains('\n')
		|| Text.contains('\r')
		|| Text.contains('\0')
	{
		return None;
	}

	Some(Text)
}

/// Lexically remove `.` and `..` components without touching the filesystem.
fn Clean(At:&Path) -> PathBuf {
	let mut Out = PathBuf::new();

	for Component in At.components() {
		match Component {
			Component::CurDir => {},

			Component::ParentDir => {
				let _ = Out.pop();
			},

			Other => Out.push(Other.as_os_str()),
		}
	}

	Out
}

/// Resolve a manifest key path to the output file it describes under the
/// context's `OUT_DIR`.
fn Output_Path(Context:&Context, Path:&str) -> PathBuf {
	let Given = PathBuf::from(Path);

	if Given.is_absolute() { Given } else { Context.Target.join(Given) }
}

/// The manifest file inside the cache directory.
fn Manifest_Path(Dir:&Path) -> PathBuf { Dir.join(MANIFEST) }

/// The object file for one output digest.
fn Object_Path(Dir:&Path, Digest:&str) -> PathBuf {
	Dir.join(OBJECTS).join(format!("{Digest}.js"))
}

/// Read the manifest; a missing, unreadable or malformed file reads as empty
/// (every output misses and the next commit rewrites it).
fn Read(Dir:&Path) -> BTreeMap<String, Entry> {
	let Ok(Text) = std::fs::read_to_string(Manifest_Path(Dir)) else {
		return BTreeMap::new();
	};

	Parse(&Text)
}

/// Parse manifest text: the header must match the current format, comments and
/// blank lines are skipped, malformed rows are ignored, and a repeated path
/// keeps the last valid row.
fn Parse(Text:&str) -> BTreeMap<String, Entry> {
	let mut Entries = BTreeMap::new();

	let mut Lines = Text.lines();

	if Lines.next() != Some(HEADER.trim_end_matches('\n')) {
		return Entries;
	}

	for Line in Lines {
		if Line.is_empty() || Line.starts_with('#') {
			continue;
		}

		let Parts:Vec<&str> = Line.split('\t').collect();

		let [Input, Output, Path, Used] = Parts.as_slice() else {
			continue;
		};

		let Ok(Used) = Used.parse::<u64>() else {
			continue;
		};

		if !Is_Digest(Input) || !Is_Digest(Output) || !Valid_Path(Path) {
			continue;
		}

		Entries.insert(
			Path.to_string(),
			Entry { Input:Input.to_string(), Output:Output.to_string(), Used },
		);
	}

	Entries
}

/// Render the manifest deterministically: header plus rows sorted by path.
fn Render(Entries:&BTreeMap<String, Entry>) -> String {
	let mut Text = String::from(HEADER);

	for (Path, Entry) in Entries {
		Text.push_str(&Entry.Input);

		Text.push('\t');

		Text.push_str(&Entry.Output);

		Text.push('\t');

		Text.push_str(Path);

		Text.push('\t');

		Text.push_str(&Entry.Used.to_string());

		Text.push('\n');
	}

	Text
}

/// Write the manifest atomically, leaving identical bytes untouched.
fn Write_Manifest(
	Dir:&Path,

	Entries:&BTreeMap<String, Entry>,
) -> std::io::Result<()> {
	let At = Manifest_Path(Dir);

	let Text = Render(Entries);

	if std::fs::read_to_string(&At).ok().as_deref() == Some(Text.as_str()) {
		return Ok(());
	}

	Write_Atomic(&At, Text.as_bytes())
}

/// Write `Bytes` to `At` through a sibling temp file and a rename, creating
/// parent directories; the temp file is removed on any failure.
fn Write_Atomic(At:&Path, Bytes:&[u8]) -> std::io::Result<()> {
	if let Some(Parent) = At.parent() {
		if !Parent.as_os_str().is_empty() {
			std::fs::create_dir_all(Parent)?;
		}
	}

	let Temp = At.with_file_name(format!(
		"{TEMP_PREFIX}{}-{}",
		std::process::id(),
		NEXT.fetch_add(1, Ordering::Relaxed)
	));

	if let Err(Why) = std::fs::write(&Temp, Bytes) {
		let _ = std::fs::remove_file(&Temp);

		return Err(Why);
	}

	match std::fs::rename(&Temp, At) {
		Ok(()) => Ok(()),

		Err(Why) => {
			let _ = std::fs::remove_file(&Temp);

			Err(Why)
		},
	}
}

/// SHA-256 digest of `Bytes` as 64 lower-case hex characters, for callers
/// building content-addressed keys or tree archives.
pub(crate) fn Digest(Bytes:&[u8]) -> String { Hash::Digest(Bytes) }

/// Write one file through the cache's sibling temp file and rename.
pub(crate) fn Write_File(At:&Path, Bytes:&[u8]) -> std::io::Result<()> {
	Write_Atomic(At, Bytes)
}

/// A 64-character lower-case hex SHA-256.
fn Is_Digest(Value:&str) -> bool {
	Value.len() == 64
		&& Value
			.bytes()
			.all(|Each| Each.is_ascii_digit() || (b'a'..=b'f').contains(&Each))
}

/// Whether a manifest path can be stored on one TSV line.
fn Valid_Path(Value:&str) -> bool {
	!Value.is_empty()
		&& !Value.contains('\t')
		&& !Value.contains('\n')
		&& !Value.contains('\r')
		&& !Value.contains('\0')
}

/// SHA-256 of an existing file's bytes; an I/O error is `Err`.
fn Digest_File(At:&Path) -> std::io::Result<String> {
	Ok(Hash::Digest(&std::fs::read(At)?))
}

/// Read the object named by `Expected` only when its bytes still hash to that
/// digest; a missing, unreadable or corrupt object is `None`.
fn Read_Object(Dir:&Path, Expected:&str) -> Option<Vec<u8>> {
	if !Is_Digest(Expected) {
		return None;
	}

	let Bytes = std::fs::read(Object_Path(Dir, Expected)).ok()?;

	(Hash::Digest(&Bytes) == Expected).then_some(Bytes)
}

/// Store one output blob under its content digest, atomically.
fn Write_Object(Dir:&Path, Digest:&str, Bytes:&[u8]) -> std::io::Result<()> {
	Write_Atomic(&Object_Path(Dir, Digest), Bytes)
}

/// The held cache lock; removes its file on drop only while it still carries
/// this acquisition's token, so a lock stolen after the stale threshold is
/// never removed by its original owner.
struct Lock {
	At:PathBuf,

	Token:String,
}

impl Drop for Lock {
	fn drop(&mut self) {
		if std::fs::read_to_string(&self.At).ok().as_deref()
			== Some(self.Token.as_str())
		{
			let _ = std::fs::remove_file(&self.At);
		}
	}
}

/// Acquire the per-directory cache lock, waiting at most `Wait`. Returns
/// `None` on contention or when the cache directory cannot be written;
/// callers then skip the cache write and keep the output.
fn Acquire(Context:&Context, Wait:std::time::Duration) -> Option<Lock> {
	std::fs::create_dir_all(&Context.Dir).ok()?;

	let At = Context.Dir.join(LOCK_FILE);

	let Deadline = std::time::Instant::now() + Wait;

	loop {
		match std::fs::OpenOptions::new().write(true).create_new(true).open(&At)
		{
			Ok(mut File) => {
				let Token = format!(
					"{}\t{}\n",
					std::process::id(),
					NEXT.fetch_add(1, Ordering::Relaxed)
				);

				if std::io::Write::write_all(&mut File, Token.as_bytes())
					.is_err()
				{
					let _ = std::fs::remove_file(&At);

					return None;
				}

				return Some(Lock { At, Token });
			},

			Err(Why) if Why.kind() == std::io::ErrorKind::AlreadyExists => {
				let Stale = std::fs::metadata(&At)
					.ok()
					.and_then(|Meta| Meta.modified().ok())
					.and_then(|Time| Time.elapsed().ok())
					.map(|Age| Age >= Context.Limits.Lock_Stale)
					.unwrap_or(false);

				if Stale {
					let _ = std::fs::remove_file(&At);

					continue;
				}

				if std::time::Instant::now() >= Deadline {
					return None;
				}

				std::thread::sleep(std::time::Duration::from_millis(20));
			},

			Err(_) => return None,
		}
	}
}

/// Refresh one hit row's last-used timestamp at most once per `Refresh`, under
/// a non-blocking lock attempt. Best effort: a busy lock or failed write only
/// leaves the row older, never delays or fails the hit.
fn Refresh(Context:&Context, Key:&Key, Seen:&Entry) {
	let Now = Now_Secs();

	if std::time::Duration::from_secs(Now.saturating_sub(Seen.Used))
		< Context.Limits.Refresh
	{
		return;
	}

	let Some(_Lock) = Acquire(Context, std::time::Duration::ZERO) else {
		return;
	};

	let mut Entries = Read(&Context.Dir);

	let Some(Current) = Entries.get_mut(&Key.Path) else {
		return;
	};

	if Current.Input != Key.Input || Current.Output != Seen.Output {
		return;
	}

	if Now <= Current.Used {
		return;
	}

	Current.Used = Now;

	let _ = Write_Manifest(&Context.Dir, &Entries);
}

/// Decide hit, restore or compile for one output without running OXC.
fn Begin_At(Context:&Context, Key:&Key, Out:&Path) -> Decision {
	let Entries = Read(&Context.Dir);

	if let Some(Entry) = Entries.get(&Key.Path) {
		if Entry.Input == Key.Input {
			if Digest_File(Out).ok().as_deref() == Some(Entry.Output.as_str()) {
				Context.Counters.Hit();

				Refresh(Context, Key, Entry);

				Trace(Context, &format!("hit: {}", Key.Path));

				return Decision::Hit;
			}

			Context.Counters.Miss(true);

			if let Some(Bytes) = Read_Object(&Context.Dir, &Entry.Output) {
				Refresh(Context, Key, Entry);

				Trace(
					Context,
					&format!("repair: {} (restored from object)", Key.Path),
				);

				return Decision::Restore(Bytes);
			}

			Trace(
				Context,
				&format!(
					"repair: {} (object missing or corrupt; recompiling)",
					Key.Path
				),
			);

			return Decision::Compile;
		}
	}

	Context.Counters.Miss(false);

	Trace(Context, &format!("miss: {}", Key.Path));

	Decision::Compile
}

/// Decide hit, restore or compile for one output tree from the caller's digest
/// of the expected outputs currently on disk.
fn Begin_Tree(Context:&Context, Key:&Key, Current:Option<&str>) -> Decision {
	let Entries = Read(&Context.Dir);

	if let Some(Entry) = Entries.get(&Key.Path) {
		if Entry.Input == Key.Input {
			if Current == Some(Entry.Output.as_str()) {
				Context.Counters.Hit();

				Refresh(Context, Key, Entry);

				Trace(Context, &format!("hit: {}", Key.Path));

				return Decision::Hit;
			}

			Context.Counters.Miss(true);

			if let Some(Bytes) = Read_Object(&Context.Dir, &Entry.Output) {
				Refresh(Context, Key, Entry);

				Trace(
					Context,
					&format!(
						"repair: {} (restored from tree object)",
						Key.Path
					),
				);

				return Decision::Restore(Bytes);
			}

			Trace(
				Context,
				&format!(
					"repair: {} (tree object missing or corrupt; \
					 recompiling)",
					Key.Path
				),
			);

			return Decision::Compile;
		}
	}

	Context.Counters.Miss(false);

	Trace(Context, &format!("miss: {}", Key.Path));

	Decision::Compile
}

/// What one collection pass removed or marked for removal.
struct Collected {
	Evicted:u64,

	Orphans:Vec<PathBuf>,

	Temps:u64,
}

/// The oldest-used row other than `Keep`, ties broken by path so eviction is
/// deterministic.
fn Oldest(Entries:&BTreeMap<String, Entry>, Keep:&str) -> Option<String> {
	Entries
		.iter()
		.filter(|(Path, _)| Path.as_str() != Keep)
		.min_by(|(Path_A, A), (Path_B, B)| {
			A.Used.cmp(&B.Used).then_with(|| Path_A.cmp(Path_B))
		})
		.map(|(Path, _)| Path.clone())
}

/// Whether `Path` was modified at least `Grace` ago.
fn Older_Than(Path:&Path, Grace:std::time::Duration) -> bool {
	std::fs::metadata(Path)
		.ok()
		.and_then(|Meta| Meta.modified().ok())
		.and_then(|Time| Time.elapsed().ok())
		.map(|Age| Age >= Grace)
		.unwrap_or(false)
}

/// Remove leftover temp files older than `Temp_Grace` from the cache directory
/// and its objects directory. Must be called with the cache lock held; a temp
/// file younger than the grace period may belong to a writer whose lock was
/// stolen and is left alone.
fn Sweep_Temps(Context:&Context) -> u64 {
	let Grace = Context.Limits.Temp_Grace;

	let mut Removed = 0u64;

	for Dir in [Context.Dir.clone(), Context.Dir.join(OBJECTS)] {
		let Ok(Entries) = std::fs::read_dir(&Dir) else {
			continue;
		};

		for Entry in Entries.flatten() {
			let Name = Entry.file_name();

			let Name = Name.to_string_lossy();

			if !Name.starts_with(TEMP_PREFIX) {
				continue;
			}

			if Older_Than(&Entry.path(), Grace)
				&& std::fs::remove_file(Entry.path()).is_ok()
			{
				Removed += 1;
			}
		}
	}

	Removed
}

/// Object files that no manifest row references and that are older than the
/// temp grace, so a concurrent writer's just-stored object is never swept.
fn Orphan_Objects(
	Context:&Context,

	Entries:&BTreeMap<String, Entry>,
) -> Vec<PathBuf> {
	let Referenced:BTreeSet<&str> =
		Entries.values().map(|Entry| Entry.Output.as_str()).collect();

	let Dir = Context.Dir.join(OBJECTS);

	let Ok(Read) = std::fs::read_dir(&Dir) else {
		return Vec::new();
	};

	let mut Out = Vec::new();

	for Entry in Read.flatten() {
		let Name = Entry.file_name();

		let Name = Name.to_string_lossy();

		let Some(Stem) = Name.strip_suffix(".js") else {
			continue;
		};

		if !Is_Digest(Stem) || Referenced.contains(Stem) {
			continue;
		}

		if Older_Than(&Entry.path(), Context.Limits.Temp_Grace) {
			Out.push(Entry.path());
		}
	}

	Out
}

/// Enforce the row/age/size limits on `Entries`, mark dead rows and orphan
/// objects, and prune stale temp files. Must be called with the cache lock
/// held. Only manifest rows, this cache's own orphan objects and its own temp
/// files are removed: output files are never deleted, and unknown files in the
/// cache directory are left untouched. `Keep` (the row just recorded) is never
/// evicted, even when it alone exceeds a cap.
fn Collect(
	Context:&Context,

	Entries:&mut BTreeMap<String, Entry>,

	Keep:&str,
) -> Collected {
	let Limits = Context.Limits;

	let Now = Now_Secs();

	let mut Evicted = 0u64;

	let mut Sizes:BTreeMap<String, u64> = BTreeMap::new();

	let mut Dead:Vec<String> = Vec::new();

	for (Path, Entry) in Entries.iter() {
		let Object = Object_Path(&Context.Dir, &Entry.Output);

		let Size = std::fs::metadata(&Object)
			.ok()
			.filter(|Meta| Meta.is_file())
			.map(|Meta| Meta.len());

		let Output_Present = Output_Path(Context, Path).is_file();

		match Size {
			Some(Size) => {
				Sizes.insert(Path.clone(), Size);
			},

			None if !Output_Present && Path.as_str() != Keep => {
				Dead.push(Path.clone());
			},

			None => {
				Sizes.insert(Path.clone(), 0);
			},
		}
	}

	for Path in Dead {
		Entries.remove(&Path);

		Evicted += 1;
	}

	if let Some(Max_Age) = Limits.Max_Age {
		let Stale:Vec<String> = Entries
			.iter()
			.filter(|(Path, Entry)| {
				Path.as_str() != Keep
					&& std::time::Duration::from_secs(
						Now.saturating_sub(Entry.Used),
					) >= Max_Age
			})
			.map(|(Path, _)| Path.clone())
			.collect();

		for Path in Stale {
			Entries.remove(&Path);

			Sizes.remove(&Path);

			Evicted += 1;
		}
	}

	if Limits.Max_Entries > 0 {
		while Entries.len() > Limits.Max_Entries {
			let Some(Victim) = Oldest(Entries, Keep) else {
				break;
			};

			Entries.remove(&Victim);

			Sizes.remove(&Victim);

			Evicted += 1;
		}
	}

	if let Some(Max_Bytes) = Limits.Max_Bytes {
		let mut Total = Sizes
			.values()
			.copied()
			.fold(0u64, |Sum, Size| Sum.saturating_add(Size));

		while Total > Max_Bytes {
			let Some(Victim) = Oldest(Entries, Keep) else {
				break;
			};

			Entries.remove(&Victim);

			Total = Total.saturating_sub(Sizes.remove(&Victim).unwrap_or(0));

			Evicted += 1;
		}
	}

	let Orphans = Orphan_Objects(Context, Entries);

	let Temps = Sweep_Temps(Context);

	Collected { Evicted, Orphans, Temps }
}

/// Remove the orphan objects collection marked; returns how many were removed.
fn Remove_Orphans(Paths:&[PathBuf]) -> u64 {
	let mut Removed = 0u64;

	for Path in Paths {
		if std::fs::remove_file(Path).is_ok() {
			Removed += 1;
		}
	}

	Removed
}

/// Record `Code`'s digest for a compile under the cache lock, then collect.
/// Every cache I/O failure is ignored; the output is already written.
fn Record(Context:&Context, Key:&Key, Code:&[u8]) {
	let Output = Hash::Digest(Code);

	let _ = Write_Object(&Context.Dir, &Output, Code);

	let Some(_Lock) = Acquire(Context, Context.Limits.Lock_Wait) else {
		Trace(
			Context,
			&format!("miss (lock busy; not recorded): {}", Key.Path),
		);

		return;
	};

	let mut Entries = Read(&Context.Dir);

	Entries.insert(
		Key.Path.clone(),
		Entry { Input:Key.Input.clone(), Output, Used:Now_Secs() },
	);

	let Report = Collect(Context, &mut Entries, &Key.Path);

	let Written = Write_Manifest(&Context.Dir, &Entries).is_ok();

	let Objects = if Written { Remove_Orphans(&Report.Orphans) } else { 0 };

	Context.Counters.Pruned(
		if Written { Report.Evicted } else { 0 },
		Report.Temps,
		Objects,
	);

	if Report.Evicted > 0 || Report.Temps > 0 || Objects > 0 {
		let Totals = Context.Counters.Snapshot();

		Trace(
			Context,
			&format!(
				"gc: pruned {} row(s), {} object(s) and {} temp file(s); \
				 totals hits={} misses={} repairs={} pruned={}",
				Report.Evicted,
				Objects,
				Report.Temps,
				Totals.Hits,
				Totals.Misses,
				Totals.Repairs,
				Totals.Pruned,
			),
		);
	}
}

/// Distinguishes sibling temp files and lock tokens written by one process.
static NEXT:AtomicU64 = AtomicU64::new(0);

#[cfg(test)]
mod Tests {
	include!("Cache/Tests.rs");
}

/// SHA-256 over bytes for content-addressed keys.
mod Hash {
	include!("Cache/Hash.rs");
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Component, Path, PathBuf},
	sync::{
		Arc,
		OnceLock,
		atomic::{AtomicU64, Ordering},
	},
};
