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
//! - `Session::Begin() -> Decision`: read the typed `Hosted::Cache::Manager`
//!   entry for this output (`rest-build` namespace); when the entry records
//!   this input digest and the existing output file's SHA-256 equals the
//!   recorded output digest, `Hit` (skip compile and write); when the input
//!   digest matches but the output is missing or altered, `Restore` the
//!   verified content-addressed object bytes when present, else `Compile` to
//!   repair; otherwise a miss that compiles.
//! - `Session::Restore(Bytes)` / `Session::Finish(Code)`: write the output
//!   atomically (sibling temp file then rename, creating parents); `Finish`
//!   also stores the object blob, publishes the typed manager entry atomically,
//!   then collects dead/aged/over-cap rows, orphan objects and stale temp files
//!   through the manager's guarded API.
//! - `Context::For_Target(Target) -> Option<Context>`: resolve the same cache
//!   directory, limits and process counters for a caller that owns an output
//!   tree instead of the build script's `OUT_DIR` (`None` when the gate is off
//!   or the current directory cannot be read).
//! - `Tree_Session::Of(Context, Namespace, Out, Input) ->
//!   Option<Tree_Session>`: key a whole output tree under `<Namespace>` with
//!   name `<Out relative to Target>`; `Begin(Current_Output_Digest)` applies
//!   the same hit/restore/miss decision as `Session::Begin` except that the
//!   caller computes the digest of the expected output files, and
//!   `Finish(Archive)` records a verified tree object without writing an output
//!   file itself. Extension compilation uses the `extension-tree` namespace and
//!   runtime package placement uses the `extension-packages` namespace.
//! - `Load_Bundle(Context, Identity) / Store_Bundle(Context, Identity, Archive)
//!   / Read_Bundle_Object(Context, Digest) / Refresh_Bundle(Context, Key,
//!   Used)`: storage for Rolldown bundle records under the `rest-bundle`
//!   namespace. The identity digest is the manager slot name and payload
//!   input; the archive object holds the bundle's files, output list and
//!   verified source-dependency closure. `Bundler::Cache` owns the identity,
//!   closure verification, archive codec and hit/restore/rebuild decision;
//!   this owner stores the object, publishes the record atomically and runs the
//!   same collection pass as every other record.
//! - `MUST` never fail a build because cache I/O failed: an unreadable,
//!   malformed, stale or unwritable manager entry or object degrades to a
//!   miss/compile and the existing output write still runs. Output write
//!   failures still propagate.
//! - `MUST` bound cache growth: after recording a miss, collection removes dead
//!   rows whose object and output are both gone (guarded `Manager::Evict`),
//!   collects rows older than `LAND_REACTOR_REST_CACHE_MAX_AGE_SECS` (default
//!   30 days) or beyond `LAND_REACTOR_REST_CACHE_MAX_ENTRIES` (default 4096)
//!   through `Manager::Collect_Keeping` (oldest-used first, ties by logical
//!   path), evicts rows beyond `LAND_REACTOR_REST_CACHE_MAX_BYTES` (default 512
//!   MiB of referenced object files) through guarded `Manager::Evict`, removes
//!   orphan object files no row references once older than the temp grace, and
//!   sweeps stale `.land-cache-*` temp files through the manager. `0` disables
//!   the matching entry/age/size cap; the just-recorded row is protected from
//!   every eviction. Collection only edits manager entries, this cache's own
//!   objects and temp files; it never deletes an output file.
//! - `MUST` serialize collection and last-used refreshes with the shared
//!   manager lock `<dir>/.land-cache.lock`; entry publication is an atomic
//!   temp-sibling rename, so a busy lock never loses the output or blocks a
//!   record. Contention waits `LAND_REACTOR_REST_CACHE_LOCK_MS` (default 2000
//!   ms) for collection and then leaves collection best effort; a lock older
//!   than `LAND_REACTOR_REST_CACHE_LOCK_STALE_MS` (default 300000 ms) may be
//!   stolen. Hits read the atomically replaced entry without the lock and
//!   refresh their last-used time through `Manager::Refresh` at most once per
//!   `LAND_REACTOR_REST_CACHE_REFRESH_SECS` (default 300 s) using a
//!   non-blocking lock attempt.
//! - `MUST` hold an advisory manager slot lease while a restore reads its
//!   verified object and while a record stores its object and entry, so a
//!   concurrent collection in another worktree sharing the cache never evicts
//!   the row or its object under an in-flight restore or record.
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
//!   the workspace root) or the shared
//!   `<Hosted::Cache::Shared::Root>/rest-build-cache`, i.e.
//!   `<main-workspace>/Target/build-reactor/rest-build-cache` shared by every
//!   worktree and agent of the checkout (`LAND_SHARED_CACHE` overrides the
//!   shared base); the workspace root is the nearest ancestor `Cargo.toml`
//!   with a `[workspace]` table. Single
//!   output records live in the `rest-build` manager namespace with name the
//!   output path relative to `OUT_DIR` (absolute only when outside it), so a
//!   new `OUT_DIR` can restore verified objects without recompiling; tree
//!   records live in the `extension-tree` and `extension-packages` namespaces.
//! - Cache layout: manager entries under `entries/<namespace>/<slot>/...`
//!   (`land.cache-entry/1` envelope with producer `FORMAT`, source the input
//!   digest and typed payload `{ Input, Output }`); `objects/<digest>.js`
//!   stores verified output bytes or a caller-owned tree archive;
//!   `<dir>/.land-cache.lock` is the manager lock and `.land-cache-*` is the
//!   temp prefix. The retired `manifest.tsv` and `.land-rest-cache.lock` are
//!   inert unknown files. Unknown files in the cache directory and objects
//!   directory are left untouched.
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

/// Record/key format version (also the manager producer identity). Bump it
/// when the key or record semantics change.
const FORMAT:&str = "land-rest-build-cache/1";

/// Compile pipeline version tag; bump alongside `Compile.rs` changes that the
/// embedded source digest does not cover.
const GENERATOR:&str = "rest-build-compile/1";

/// Content-addressed object directory inside the cache directory.
const OBJECTS:&str = "objects";

/// Cache namespace of single-output compile records in the shared manager.
const NAMESPACE:&str = "rest-build";

/// Cache namespace of Rolldown bundle records in the shared manager.
pub(crate) const BUNDLE_NAMESPACE:&str = "rest-bundle";

/// Prefix of sibling temp files written by this cache (objects and cached
/// output writes); the shared manager sweeps the same prefix below its root.
const TEMP_PREFIX:&str = Hosted::Cache::Manager::Temp_Prefix;

use Hosted::Cache::Limits;

/// Whether the reactor build cache is enabled for this process.
pub(crate) fn Enabled() -> bool { Hosted::Cache::Enabled::Fn() }

/// Print one rest-build-cache decision or collection summary when tracing is
/// on.
pub(crate) fn Trace(Context:&Context, What:&str) {
	if Context.Limits.Trace {
		Hosted::BestEffort_Stderr!(
			"[land-reactor-build] rest-build-cache {What}"
		);
	}
}

/// Where the cache lives, which output root rows are relative to, and how the
/// counters are shared.
#[derive(Clone)]
pub(crate) struct Context {
	/// Cache directory holding manager `entries/`, `objects/` and the lock.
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

		let CWD = std::env::current_dir().ok()?;

		let Workspace = Hosted::File::Workspace_Root::Fn(&CWD).unwrap_or(CWD);

		let Target = PathBuf::from(Hosted::Environment::Read::OS("OUT_DIR")?);

		Some(Self {
			Dir:Self::Dir_Of(&Workspace),

			Target,

			Limits:Limits::From_Env("LAND_REACTOR_REST_CACHE"),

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

		let CWD = std::env::current_dir().ok()?;

		let Workspace = Hosted::File::Workspace_Root::Fn(&CWD).unwrap_or(CWD);

		Some(Self {
			Dir:Self::Dir_Of(&Workspace),

			Target:Target.to_path_buf(),

			Limits:Limits::From_Env("LAND_REACTOR_REST_CACHE"),

			Counters:Global_Counters(),
		})
	}

	/// The cache directory for one workspace: `LAND_REACTOR_REST_CACHE`
	/// (absolute, or relative to the workspace) or the shared
	/// `<Hosted::Cache::Shared::Root>/rest-build-cache`.
	fn Dir_Of(Workspace:&Path) -> PathBuf {
		match Hosted::Environment::Read::String("LAND_REACTOR_REST_CACHE") {
			Some(Explicit) if !Explicit.trim().is_empty() => {
				let Given = PathBuf::from(Explicit.trim());

				if Given.is_absolute() { Given } else { Workspace.join(Given) }
			},

			_ => Hosted::Cache::Shared::Root(Workspace).join("rest-build-cache"),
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

	Hosted::BestEffort_Stderr!(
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

/// One output's key: manager namespace, logical record name, display path and
/// the digest of every input factor.
#[derive(Clone)]
struct Key {
	/// Manager namespace: `rest-build` for one output, or the tree namespace.
	Namespace:String,

	/// Logical record name: output path relative to `OUT_DIR` (or absolute
	/// outside it) for one output, or the tree path relative to `Target`.
	Name:String,

	/// Display path used by traces: `Name`, or `<Namespace>/<Name>` for trees.
	Path:String,

	/// Digest of generator identity, module format, source path and bytes.
	Input:String,
}

/// Typed manager payload of one record: the input digest that produced
/// `Output` at this record's name.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Payload {
	Input:String,

	Output:String,
}

/// One record view for decisions and tests: the input digest that produced
/// `Output` and when the entry was last written or used (Unix milliseconds,
/// the manager's `Updated` stamp).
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
		Hosted::File::WriteAtomicBytes::Fn(&self.Out, Bytes)
			.map_err(std::io::Error::other)
	}

	/// Write the freshly compiled output atomically and record it in the
	/// cache. Output write errors propagate; cache I/O errors never do.
	pub(crate) fn Finish(&self, Code:&[u8]) -> std::io::Result<()> {
		Hosted::File::WriteAtomicBytes::Fn(&self.Out, Code)
			.map_err(std::io::Error::other)?;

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
		if !Hosted::Digest::Is_Canonical::Fn(Input) {
			return None;
		}

		if !Hosted::Cache::Key::Valid_Identifier(Namespace) {
			return None;
		}

		let Relative = Key_Path(Out, &Context.Target)?;

		let Path = format!("{Namespace}/{Relative}");

		if !Hosted::Cache::Valid_Path::Fn(&Path) {
			return None;
		}

		Some(Self {
			Context:Context.clone(),

			Key:Key {
				Namespace:Namespace.to_string(),

				Name:Relative,

				Path,

				Input:Input.to_string(),
			},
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
/// `Cargo.lock` and `Syntactic` TypeScript sources. Computed once per process;
/// `None` when a Syntactic source cannot be read, so the compile runs uncached
/// instead of keying on a partial tree.
fn Generator_Tag() -> Option<&'static str> {
	static CACHED:OnceLock<Option<String>> = OnceLock::new();

	CACHED
		.get_or_init(|| {
			let Compiler = Hash::Digest(include_str!("Compile.rs").as_bytes());

			let Workspace = std::env::current_dir()
				.ok()
				.and_then(|CWD| Hosted::File::Workspace_Root::Fn(&CWD));

			let Lock = Workspace
				.as_deref()
				.and_then(|Root| std::fs::read(Root.join("Cargo.lock")).ok())
				.map(|Bytes| Hash::Digest(&Bytes))
				.unwrap_or_else(|| String::from("-"));

			let Syntactic = match Workspace.as_deref() {
				Some(Root) => match Syntactic_Tag(Root) {
					Ok(Tag) => Tag,

					Err(_) => return None,
				},

				None => String::from("-"),
			};

			Some(format!(
				"{FORMAT}\0{GENERATOR}\0{}\0compile={Compiler}\0lock={Lock}\0syntactic={Syntactic}",

				env!("CARGO_PKG_VERSION"),
			))
		})
		.as_deref()
}

/// Best-effort digest of `Substrate/Syntactic/Source/TypeScript` under
/// `Workspace`; `-` when that tree is absent or empty.
fn Syntactic_Tag(Workspace:&Path) -> Result<String, String> {
	let Root = Workspace
		.join("Substrate")
		.join("Syntactic")
		.join("Source")
		.join("TypeScript");

	let mut Files = Vec::new();

	if let Err(Why) =
		Hosted::Cache::Collect_Sources::Fn(&Root, &Root, &mut Files)
	{
		let Absent = std::fs::metadata(&Root)
			.err()
			.is_some_and(|Error| Error.kind() == std::io::ErrorKind::NotFound);

		if !Absent {
			return Err(Why);
		}

		Files.clear();
	}

	Files.sort();

	let mut Material = Vec::new();

	for Rel in &Files {
		let At = Root.join(Rel);

		let Bytes = std::fs::read(&At)
			.map_err(|Why| format!("{}: {Why}", At.display()))?;

		Material.extend_from_slice(Rel.as_bytes());

		Material.push(0);

		Material.extend_from_slice(Hash::Digest(&Bytes).as_bytes());

		Material.push(b'\n');
	}

	if Material.is_empty() {
		Ok(String::from("-"))
	} else {
		Ok(Hash::Digest(&Material))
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

	let Name = Hosted::Path::Slash::Fn(&File.to_string_lossy());

	let Tag = Generator_Tag()?;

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

	Some(Key {
		Namespace:NAMESPACE.to_string(),

		Name:Path.clone(),

		Path,

		Input:Hash::Digest(&Material),
	})
}

/// Normalize `Out` to a manifest key: relative to `Target` (forward slashes)
/// when beneath it, otherwise the cleaned absolute path.
fn Key_Path(Out:&Path, Target:&Path) -> Option<String> {
	let Cleaned = Hosted::Cache::Clean::Fn(Out);

	let Root = Hosted::Cache::Clean::Fn(Target);

	let Shown = Cleaned
		.strip_prefix(&Root)
		.ok()
		.filter(|Rel| !Rel.as_os_str().is_empty())
		.map(Path::to_path_buf)
		.unwrap_or(Cleaned);

	let Text = Hosted::Path::Slash::Fn(&Shown.to_string_lossy());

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

/// Resolve a manifest key path to the output file it describes under the
/// context's `OUT_DIR`.
fn Output_Path(Context:&Context, Path:&str) -> PathBuf {
	let Given = PathBuf::from(Path);

	if Given.is_absolute() { Given } else { Context.Target.join(Given) }
}

/// The object file for one output digest.
fn Object_Path(Dir:&Path, Digest:&str) -> PathBuf {
	Dir.join(OBJECTS).join(format!("{Digest}.js"))
}

/// The shared manager over this context's cache directory and limits.
fn Manager_For(Context:&Context) -> Hosted::Cache::Manager::Manager {
	Manager_With_Limits(Context, Context.Limits)
}

/// The shared manager over this context's cache directory with `Limits`.
fn Manager_With_Limits(
	Context:&Context,

	Limits:Limits,
) -> Hosted::Cache::Manager::Manager {
	Hosted::Cache::Manager::Manager::New(
		&Context.Dir,
		Hosted::Cache::Policy::Struct::Persistent().With_Limits(Limits),
	)
}

/// The manager key of one compile or tree record.
fn Manager_Key(Key:&Key) -> Option<Hosted::Cache::Key::Key> {
	let Source = if Key.Namespace == BUNDLE_NAMESPACE {
		FORMAT
	} else {
		Key.Input.as_str()
	};

	Hosted::Cache::Key::Key::Of(&Key.Namespace, &Key.Name, FORMAT, Source)
		.ok()
}

/// The manager key naming an existing envelope.
fn Manager_Key_Of_Envelope(
	Envelope:&Hosted::Cache::Entry::Entry,
) -> Option<Hosted::Cache::Key::Key> {
	Hosted::Cache::Key::Key::Of(
		&Envelope.Namespace,
		&Envelope.Name,
		&Envelope.Producer,
		&Envelope.Source,
	)
	.ok()
}

/// The logical record path of one envelope: `Name` in `rest-build`, or
/// `<Namespace>/<Name>` for a tree record.
fn Logical_Path(Namespace:&str, Name:&str) -> String {
	if Namespace == NAMESPACE {
		Name.to_string()
	} else {
		format!("{Namespace}/{Name}")
	}
}

/// Decode one envelope's typed record and logical path; malformed payloads or
/// non-canonical digests are ignored.
fn Decode_Envelope(
	Envelope:&Hosted::Cache::Entry::Entry,
) -> Option<(String, Entry)> {
	if Envelope.Producer != FORMAT {
		return None;
	}

	let Payload:Payload =
		serde_json::from_value(Envelope.Payload.clone()).ok()?;

	if !Hosted::Digest::Is_Canonical::Fn(&Payload.Input)
		|| !Hosted::Digest::Is_Canonical::Fn(&Payload.Output)
	{
		return None;
	}

	Some((
		Logical_Path(&Envelope.Namespace, &Envelope.Name),
		Entry {
			Input:Payload.Input,

			Output:Payload.Output,

			Used:Envelope.Updated,
		},
	))
}

/// Read every valid record as a logical-path map (tests and inspection).
#[cfg(test)]
fn Read(Dir:&Path) -> BTreeMap<String, Entry> {
	let Manager = Hosted::Cache::Manager::Manager::New(
		Dir,
		Hosted::Cache::Policy::Struct::Persistent()
			.With_Limits(Limits::default()),
	);

	let mut Entries = BTreeMap::new();

	for Envelope in Manager.Entries() {
		if let Some((Path, Entry)) = Decode_Envelope(&Envelope) {
			Entries.insert(Path, Entry);
		}
	}

	Entries
}

/// SHA-256 digest of `Bytes` as 64 lower-case hex characters, for callers
/// building content-addressed keys or tree archives.
pub(crate) fn Digest(Bytes:&[u8]) -> String { Hash::Digest(Bytes) }

/// Write one file through the cache's sibling temp file and rename.
pub(crate) fn Write_File(At:&Path, Bytes:&[u8]) -> std::io::Result<()> {
	Hosted::File::WriteAtomicBytes::Fn(At, Bytes)
		.map_err(std::io::Error::other)
}

/// SHA-256 of an existing file's bytes; an I/O error is `Err`.
fn Digest_File(At:&Path) -> std::io::Result<String> {
	Ok(Hash::Digest(&std::fs::read(At)?))
}

/// Read the object named by `Expected` only when its bytes still hash to that
/// digest; a missing, unreadable or corrupt object is `None`.
fn Read_Object(Dir:&Path, Expected:&str) -> Option<Vec<u8>> {
	if !Hosted::Digest::Is_Canonical::Fn(Expected) {
		return None;
	}

	let Bytes = std::fs::read(Object_Path(Dir, Expected)).ok()?;

	(Hash::Digest(&Bytes) == Expected).then_some(Bytes)
}

/// Store one output blob under its content digest, atomically.
fn Write_Object(Dir:&Path, Digest:&str, Bytes:&[u8]) -> std::io::Result<()> {
	Hosted::File::WriteAtomicBytes::Fn(&Object_Path(Dir, Digest), Bytes)
		.map_err(std::io::Error::other)
}

/// Look up the valid record for `Key` through the shared manager; a missing,
/// stale, corrupt or mismatched entry is `None`.
fn Lookup(
	Context:&Context,

	Key:&Key,
) -> Option<(Entry, Hosted::Cache::Key::Key)> {
	let Manager_Key = Manager_Key(Key)?;

	let Manager = Manager_For(Context);

	let Hosted::Cache::Manager::Read::Hit(Envelope) =
		Manager.Read_Entry(&Manager_Key)
	else {
		return None;
	};

	let (Path, Entry) = Decode_Envelope(&Envelope)?;

	if Path != Key.Path || Entry.Input != Key.Input {
		return None;
	}

	Some((Entry, Manager_Key))
}

/// Outcome of reading one bundle record from the shared manager.
pub(crate) enum Bundle_Load {
	/// The record exists and names the archive object for this identity.
	Found {
		Output:String,

		Used:u64,

		Manager_Key:Hosted::Cache::Key::Key,
	},

	/// No record exists for this identity.
	Missing,

	/// The slot holds a record for another producer or schema.
	Stale,

	/// The record envelope or payload is unreadable or mismatched.
	Corrupt,
}

/// The manager key of one bundle record: the identity digest is the slot name,
/// the schema tag is both producer and source.
fn Bundle_Key(Identity:&str) -> Option<Hosted::Cache::Key::Key> {
	Hosted::Cache::Key::Key::Of(BUNDLE_NAMESPACE, Identity, FORMAT, FORMAT)
		.ok()
}

/// Read one bundle record keyed by its identity digest.
pub(crate) fn Load_Bundle(Context:&Context, Identity:&str) -> Bundle_Load {
	let Some(Manager_Key) = Bundle_Key(Identity) else {
		return Bundle_Load::Corrupt;
	};

	let Manager = Manager_For(Context);

	match Manager.Read_Entry(&Manager_Key) {
		Hosted::Cache::Manager::Read::Hit(Envelope) => {
			let Ok(Payload) =
				serde_json::from_value::<Payload>(Envelope.Payload)
			else {
				return Bundle_Load::Corrupt;
			};

			if Payload.Input != Identity
				|| !Hosted::Digest::Is_Canonical::Fn(&Payload.Output)
			{
				return Bundle_Load::Corrupt;
			}

			Bundle_Load::Found {
				Output:Payload.Output,

				Used:Envelope.Updated,

				Manager_Key,
			}
		},

		Hosted::Cache::Manager::Read::Miss => Bundle_Load::Missing,

		Hosted::Cache::Manager::Read::Stale => Bundle_Load::Stale,

		Hosted::Cache::Manager::Read::Corrupt => Bundle_Load::Corrupt,
	}
}

/// Read the archive object named by `Expected` only when its bytes still hash
/// to that digest.
pub(crate) fn Read_Bundle_Object(
	Context:&Context,

	Expected:&str,
) -> Option<Vec<u8>> {
	Read_Object(&Context.Dir, Expected)
}

/// Refresh one bundle hit's last-used timestamp at most once per `Refresh`
/// through the manager's non-blocking refresh. Best effort.
pub(crate) fn Refresh_Bundle(
	Context:&Context,

	Manager_Key:&Hosted::Cache::Key::Key,

	Used:u64,
) {
	let Now = Hosted::Time::Now_Millis::Fn();

	let Interval =
		u64::try_from(Context.Limits.Refresh.as_millis()).unwrap_or(u64::MAX);

	if Now.saturating_sub(Used) < Interval {
		return;
	}

	let _ = Manager_For(Context).Refresh(Manager_Key);
}

/// Store one bundle archive under its content digest, publish the record for
/// `Identity` atomically, then run the shared collection pass. Every cache I/O
/// failure is ignored; the bundle output is already written.
pub(crate) fn Store_Bundle(
	Context:&Context,

	Identity:&str,

	Archive:&[u8],
) -> bool {
	let Output = Hash::Digest(Archive);

	if Write_Object(&Context.Dir, &Output, Archive).is_err() {
		return false;
	}

	let Some(Manager_Key) = Bundle_Key(Identity) else {
		return false;
	};

	let Manager = Manager_For(Context);

	let _Lease = Manager.Lease(&Manager_Key);

	if Manager
		.Write(
			&Manager_Key,
			&Payload { Input:Identity.to_string(), Output },
		)
		.is_err()
	{
		return false;
	}

	let Keep = Key {
		Namespace:BUNDLE_NAMESPACE.to_string(),

		Name:Identity.to_string(),

		Path:Logical_Path(BUNDLE_NAMESPACE, Identity),

		Input:Identity.to_string(),
	};

	let Report = Collect(Context, &Manager, &Keep);

	let Objects = Remove_Orphans(&Report.Orphans);

	Context.Counters.Pruned(Report.Evicted, Report.Temps, Objects);

	true
}

/// Refresh one hit row's last-used timestamp at most once per `Refresh`
/// through the manager's non-blocking refresh. Best effort: a busy lock or
/// failed write only leaves the row older, never delays or fails the hit.
fn Refresh(
	Context:&Context,

	Manager_Key:&Hosted::Cache::Key::Key,

	Seen:&Entry,
) {
	let Now = Hosted::Time::Now_Millis::Fn();

	let Interval =
		u64::try_from(Context.Limits.Refresh.as_millis()).unwrap_or(u64::MAX);

	if Now.saturating_sub(Seen.Used) < Interval {
		return;
	}

	let _ = Manager_For(Context).Refresh(Manager_Key);
}

/// Decide hit, restore or compile for one output without running OXC.
fn Begin_At(Context:&Context, Key:&Key, Out:&Path) -> Decision {
	let Some((Entry, Manager_Key)) = Lookup(Context, Key) else {
		Context.Counters.Miss(false);

		Trace(Context, &format!("miss: {}", Key.Path));

		return Decision::Compile;
	};

	if Digest_File(Out).ok().as_deref() == Some(Entry.Output.as_str()) {
		Context.Counters.Hit();

		Refresh(Context, &Manager_Key, &Entry);

		Trace(Context, &format!("hit: {}", Key.Path));

		return Decision::Hit;
	}

	Context.Counters.Miss(true);

	let _Lease = Manager_For(Context).Lease(&Manager_Key);

	if let Some(Bytes) = Read_Object(&Context.Dir, &Entry.Output) {
		Refresh(Context, &Manager_Key, &Entry);

		Trace(Context, &format!("repair: {} (restored from object)", Key.Path));

		return Decision::Restore(Bytes);
	}

	Trace(
		Context,
		&format!(
			"repair: {} (object missing or corrupt; recompiling)",
			Key.Path
		),
	);

	Decision::Compile
}

/// Decide hit, restore or compile for one output tree from the caller's digest
/// of the expected outputs currently on disk.
fn Begin_Tree(Context:&Context, Key:&Key, Current:Option<&str>) -> Decision {
	let Some((Entry, Manager_Key)) = Lookup(Context, Key) else {
		Context.Counters.Miss(false);

		Trace(Context, &format!("miss: {}", Key.Path));

		return Decision::Compile;
	};

	if Current == Some(Entry.Output.as_str()) {
		Context.Counters.Hit();

		Refresh(Context, &Manager_Key, &Entry);

		Trace(Context, &format!("hit: {}", Key.Path));

		return Decision::Hit;
	}

	Context.Counters.Miss(true);

	let _Lease = Manager_For(Context).Lease(&Manager_Key);

	if let Some(Bytes) = Read_Object(&Context.Dir, &Entry.Output) {
		Refresh(Context, &Manager_Key, &Entry);

		Trace(
			Context,
			&format!("repair: {} (restored from tree object)", Key.Path),
		);

		return Decision::Restore(Bytes);
	}

	Trace(
		Context,
		&format!(
			"repair: {} (tree object missing or corrupt; recompiling)",
			Key.Path
		),
	);

	Decision::Compile
}

/// What one collection pass removed or marked for removal.
struct Collected {
	Evicted:u64,

	Orphans:Vec<PathBuf>,

	Temps:u64,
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

/// Object files that no record references and that are older than the
/// temp grace, so a concurrent writer's just-stored object is never swept.
fn Orphan_Objects(
	Context:&Context,

	Referenced:&BTreeSet<String>,
) -> Vec<PathBuf> {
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

		if !Hosted::Digest::Is_Canonical::Fn(Stem) || Referenced.contains(Stem)
		{
			continue;
		}

		if Older_Than(&Entry.path(), Context.Limits.Temp_Grace) {
			Out.push(Entry.path());
		}
	}

	Out
}

/// Enforce dead-row, age, count and referenced-byte limits through the shared
/// manager's guarded eviction/collection, mark orphan objects and sweep stale
/// temp files. Only records, this cache's own orphan objects and its own temp
/// files are removed: output files are never deleted, and unknown files in the
/// cache directory are left untouched. `Keep` (the record just written) is
/// never evicted, even when it alone exceeds a cap.
fn Collect(
	Context:&Context,

	Manager:&Hosted::Cache::Manager::Manager,

	Keep:&Key,
) -> Collected {
	let Limits = Context.Limits;

	let mut Evicted = 0u64;

	// Dead rows: both the verified object and the output file are gone.
	let mut Dead:Vec<Hosted::Cache::Key::Key> = Vec::new();

	for Envelope in Manager.Entries() {
		let Some((Path, Entry)) = Decode_Envelope(&Envelope) else {
			continue;
		};

		if Path == Keep.Path {
			continue;
		}

		if std::fs::metadata(Object_Path(&Context.Dir, &Entry.Output))
			.ok()
			.filter(|Meta| Meta.is_file())
			.is_none()
			&& !Output_Path(Context, &Path).is_file()
		{
			if let Some(Dead_Key) = Manager_Key_Of_Envelope(&Envelope) {
				Dead.push(Dead_Key);
			}
		}
	}

	for Dead_Key in Dead {
		if matches!(
			Manager.Evict(&Dead_Key),
			Hosted::Cache::Manager::Evict::Removed
				| Hosted::Cache::Manager::Evict::Absent
		) {
			Evicted = Evicted.saturating_add(1);
		}
	}

	// Age, count and corrupt-row collection plus stale temp sweep; the
	// manager's entry-byte cap is disabled because `Max_Bytes` bounds the
	// referenced object files enforced below.
	let Count_Limits = Hosted::Cache::Limits { Max_Bytes:None, ..Limits };

	let Count_Manager = Manager_With_Limits(Context, Count_Limits);

	let Snapshot = match Manager_Key(Keep) {
		Some(Keep_Key) => Count_Manager.Collect_Keeping(&Keep_Key),

		None => Count_Manager.Collect(),
	};

	Evicted = Evicted
		.saturating_add(Snapshot.Expired)
		.saturating_add(Snapshot.Evicted)
		.saturating_add(Snapshot.Corrupt_Removed);

	// Referenced-object byte cap, oldest-used first, ties by logical path.
	if let Some(Max_Bytes) = Limits.Max_Bytes {
		let mut Survivors:Vec<(String, u64, u64, Hosted::Cache::Key::Key)> =
			Vec::new();

		for Envelope in Manager.Entries() {
			let Some((Path, Entry)) = Decode_Envelope(&Envelope) else {
				continue;
			};

			let Some(Record_Key) = Manager_Key_Of_Envelope(&Envelope) else {
				continue;
			};

			Survivors.push((
				Path,
				Envelope.Updated,
				std::fs::metadata(Object_Path(&Context.Dir, &Entry.Output))
					.ok()
					.filter(|Meta| Meta.is_file())
					.map(|Meta| Meta.len())
					.unwrap_or(0),
				Record_Key,
			));
		}

		let mut Total =
			Survivors.iter().map(|Each| Each.2).fold(0u64, u64::saturating_add);

		if Total > Max_Bytes {
			Survivors.sort_by(|Left, Right| {
				Left.1.cmp(&Right.1).then_with(|| Left.0.cmp(&Right.0))
			});

			for Each in Survivors {
				if Total <= Max_Bytes {
					break;
				}

				if Each.0 == Keep.Path {
					continue;
				}

				if matches!(
					Manager.Evict(&Each.3),
					Hosted::Cache::Manager::Evict::Removed
						| Hosted::Cache::Manager::Evict::Absent
				) {
					Evicted = Evicted.saturating_add(1);

					Total = Total.saturating_sub(Each.2);
				}
			}
		}
	}

	let mut Referenced:BTreeSet<String> = BTreeSet::new();

	for Envelope in Manager.Entries() {
		if let Some((_, Entry)) = Decode_Envelope(&Envelope) {
			Referenced.insert(Entry.Output);
		}
	}

	Collected {
		Evicted,

		Orphans:Orphan_Objects(Context, &Referenced),

		Temps:Snapshot.Temps_Removed
			.saturating_add(Sweep_Hosted_Temps(
				&Context.Dir,
				Limits.Temp_Grace,
			))
			.saturating_add(Sweep_Hosted_Temps(
				&Context.Dir.join(OBJECTS),
				Limits.Temp_Grace,
			)),
	}
}

/// Remove stale sibling temporaries left by
/// `Hosted::File::WriteAtomicBytes` in `Dir`.
fn Sweep_Hosted_Temps(Dir:&Path, Grace:std::time::Duration) -> u64 {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return 0;
	};

	let mut Removed = 0u64;

	for Entry in Entries.flatten() {
		let Name = Entry.file_name();

		if !Hosted::File::WriteAtomicBytes::Is_Temp(&Name.to_string_lossy()) {
			continue;
		}

		if Older_Than(&Entry.path(), Grace)
			&& std::fs::remove_file(Entry.path()).is_ok()
		{
			Removed += 1;
		}
	}

	Removed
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

/// Record `Code`'s digest for a compile through the shared manager, then
/// collect. Every cache I/O failure is ignored; the output is already written.
fn Record(Context:&Context, Key:&Key, Code:&[u8]) {
	let Output = Hash::Digest(Code);

	let _ = Write_Object(&Context.Dir, &Output, Code);

	let Some(Manager_Key) = Manager_Key(Key) else {
		return;
	};

	let Manager = Manager_For(Context);

	// Hold an advisory slot lease while storing the object/entry so a
	// concurrent collection in another worktree never evicts the row under us.
	let _Lease = Manager.Lease(&Manager_Key);

	if Manager
		.Write(&Manager_Key, &Payload { Input:Key.Input.clone(), Output })
		.is_err()
	{
		Trace(
			Context,
			&format!("miss (cache write failed; not recorded): {}", Key.Path),
		);

		return;
	}

	let Report = Collect(Context, &Manager, Key);

	let Objects = Remove_Orphans(&Report.Orphans);

	Context.Counters.Pruned(Report.Evicted, Report.Temps, Objects);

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
	collections::BTreeSet,
	path::{Path, PathBuf},
	sync::{
		Arc,
		OnceLock,
		atomic::{AtomicU64, Ordering},
	},
};
#[cfg(test)]
use std::collections::BTreeMap;
