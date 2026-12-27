//! # Extension::Compile::Incremental: content-addressed reuse for extension
//! output trees
//!
//! ## Contract
//!
//! - `Plan::Of(Source, Out) -> Option<Plan>`: fingerprint every `.ts` file the
//!   extension compile walk selects (the same `node_modules`, `.d.ts` and
//!   `/test/` exclusions, following symlinks), the effective compile options,
//!   the CommonJS conversion options and the generator identity (format tag,
//!   crate version, best-effort workspace `Cargo.lock` and compiler, bundler,
//!   stage and cache source digests). `None` when the tree cannot be keyed
//!   safely: no `.ts` source, a read failure, an unsafe relative path, or an
//!   existing `.js` file under `Out` that is not one of the compiled outputs.
//! - `Plan::Session(Context)` opens a `Cache::Tree_Session` in the
//!   `extension-tree` namespace, keyed by the output tree relative to the cache
//!   target; the input digest covers the source files and options above.
//! - `Plan::Current()` encodes the expected outputs currently on disk and
//!   returns their SHA-256, or `None` when any expected output is missing.
//! - `Plan::Restore(Archive)` decodes a verified tree object and writes only
//!   the expected output paths atomically. An archive whose path set differs
//!   from the expected set, is malformed or carries an unsafe path answers
//!   `Ok(false)` so the caller compiles instead; an output write failure is an
//!   `Err`.
//! - `Archive_Of(Out, Expected) -> Option<Vec<u8>>`: canonical archive of the
//!   expected outputs after compile and CommonJS conversion, including
//!   Rolldown's optional shared runtime helper when it was emitted; `None` when
//!   any expected output is missing.
//!
//! ## Limits
//!
//! - Only trees whose existing `.js` files are exactly the compiled outputs are
//!   cached. A tree with extra `.js` (a prebuilt asset, a stale output for a
//!   removed source) stays on the existing scan-and-convert path.
//! - Only `.js` outputs are managed; the extension compile's default options
//!   leave source maps off and non-JS assets are untouched. The shared runtime
//!   helper `_virtual/_rolldown/runtime.js` is allowed beside the
//!   source-derived outputs and archived and restored when present.
//! - A restored tree is written one file at a time (each sibling temp then
//!   rename); a failure midway leaves the next run to detect the mismatch and
//!   repair or compile again.
//! - The generator digest is best effort: the compiler, bundler, stage, request
//!   and cache source trees are hashed from the workspace when present,
//!   `Cargo.lock` covers external OXC/Rolldown version changes, and the two
//!   extension compile sources are embedded with `include_str!`. An external
//!   dependency change without a lockfile change is not observed.
//!
//! Because: compiling an extension is only worth skipping when the final
//! CommonJS tree on disk is the one the current sources and options produce;
//! the tree object records that final state, not the intermediate ESM emit.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
	sync::OnceLock,
};

use crate::Compiler::BuildCache::Cache as Rest_Cache;

/// Archive magic and format version. Bump it when the encoding changes.
const MAGIC:&[u8] = b"land-rest-extension-tree/1\0";

/// Generator format tag included in every fingerprint.
const TREE_FORMAT:&str = "land-rest-extension-tree/1";

/// Manifest key namespace for extension output trees.
const NAMESPACE:&str = "extension-tree";

/// The compile walk's exclusions, identical to `Extension::Compile::Fn`:
/// the request there excludes `node_modules`, `.d.ts`, `/test/` and the
/// `test-all.ts` test harness, so the cache must exclude the same four or a
/// tree that contains `test-all.ts` (TypeScript language features) would
/// expect an output the compiler never emits.
const COMPILE_EXCLUDES:[&str; 4] =
	["node_modules", ".d.ts", "/test/", "test-all.ts"];

/// The compile walk's suffix, identical to `Compile::Struct::default`.
const COMPILE_PATTERN:&str = ".ts";

/// Rolldown's shared interop helper, emitted beside preserved modules when any
/// module needs it; allowed in a pure tree and archived when present.
const RUNTIME_CHUNK:&str = "_virtual/_rolldown/runtime.js";

/// The CommonJS conversion options in `CommonJsTree`; bump when any Rolldown
/// option there changes.
const CONVERSION_OPTIONS:&str = "rolldown:cjs:node:preserve-modules:\
	external-bare:no-minify:no-treeshake:no-sourcemap:no-alias:no-define:\
	no-banner:no-keepnames:no-codesplit:external-json";

/// One extension output tree's key, expected outputs and input fingerprint.
#[derive(Clone)]
pub(super) struct Plan {
	/// The output directory (`out/` or `client/out/`).
	pub(super) Out:PathBuf,

	/// Expected compiled outputs relative to `Out`, sorted, forward slashes.
	pub(super) Expected:Vec<String>,

	/// Digest of sources, options and generator identity.
	Input:String,
}

impl Plan {
	/// Fingerprint one per-file extension output tree; `None` when it cannot
	/// be cached safely and the caller must keep the existing path.
	pub(super) fn Of(Source:&Path, Out:&Path) -> Option<Self> {
		let Sources = Sources_Of(Source)?;

		if Sources.is_empty() {
			return None;
		}

		let mut Expected = Vec::with_capacity(Sources.len());

		for (Relative, ..) in &Sources {
			let Stem = Relative.strip_suffix(".ts")?;

			Expected.push(format!("{Stem}.js"));
		}

		Expected.sort();

		Expected.dedup();

		// Two sources must never map to the same output.
		if Expected.len() != Sources.len() {
			return None;
		}

		if !Pure(Out, &Expected) {
			return None;
		}

		Some(Self {
			Out:Out.to_path_buf(),
			Expected,
			Input:Fingerprint(&Sources)?,
		})
	}

	/// Open this tree's cache session under the extension-tree namespace.
	pub(super) fn Session(
		&self,

		Context:&Rest_Cache::Context,
	) -> Option<Rest_Cache::Tree_Session> {
		Rest_Cache::Tree_Session::Of(Context, NAMESPACE, &self.Out, &self.Input)
	}

	/// Digest of the expected outputs currently on disk, or `None` when any
	/// expected output is missing or unreadable.
	pub(super) fn Current(&self) -> Option<String> {
		Archive_Of(&self.Out, &self.Expected)
			.map(|Bytes| Rest_Cache::Digest(&Bytes))
	}

	/// Restore only the expected output paths (and the optional shared runtime
	/// helper) from a verified archive; an invalid or mismatched archive
	/// answers `Ok(false)` so the caller compiles instead.
	pub(super) fn Restore(&self, Archive:&[u8]) -> std::io::Result<bool> {
		let Some(Files) = Decode(Archive) else {
			return Ok(false);
		};

		let Expected:BTreeSet<&str> =
			self.Expected.iter().map(String::as_str).collect();

		// The archive holds every source-derived output plus, when Rolldown
		// emitted it, the shared runtime helper. Anything else (including a
		// duplicate) is foreign and must not be written.
		let mut Seen:BTreeSet<&str> = BTreeSet::new();

		if Files.iter().any(|(Relative, _)| {
			!Seen.insert(Relative.as_str())
				|| (!Expected.contains(Relative.as_str())
					&& Relative != RUNTIME_CHUNK)
		}) {
			return Ok(false);
		}

		if Expected.iter().any(|Relative| !Seen.contains(*Relative)) {
			return Ok(false);
		}

		drop(Seen);

		for (Relative, Bytes) in Files {
			Rest_Cache::Write_File(&self.Out.join(&Relative), &Bytes)?;
		}

		Ok(true)
	}
}

/// The canonical archive of `Expected` outputs under `Out` plus the shared
/// runtime helper when present, or `None` when any expected output is missing
/// or unreadable.
pub(super) fn Archive_Of(Out:&Path, Expected:&[String]) -> Option<Vec<u8>> {
	let mut Files = Vec::with_capacity(Expected.len() + 1);

	for Relative in Expected {
		if !Safe_Relative(Relative) {
			return None;
		}

		let Bytes = std::fs::read(Out.join(Relative)).ok()?;

		Files.push((Relative.clone(), Bytes));
	}

	// The helper is not derived from a `.ts` source, so it is not in
	// `Expected`; include it whenever it is present so a cache restore writes
	// it back beside the modules that require it.
	if !Expected.iter().any(|Each| Each == RUNTIME_CHUNK) {
		let Runtime = Out.join(RUNTIME_CHUNK);

		if Runtime.is_file() {
			let Bytes = std::fs::read(&Runtime).ok()?;

			Files.push((RUNTIME_CHUNK.to_string(), Bytes));
		}
	}

	Files.sort_by(|A, B| A.0.cmp(&B.0));

	Some(Encode(&Files))
}

/// The `.ts` files the extension compile walk would select: `(relative path,
/// absolute-or-rooted path, content digest)`, sorted by relative path.
fn Sources_Of(Source:&Path) -> Option<Vec<(String, PathBuf, String)>> {
	let mut Found:BTreeMap<String, (PathBuf, String)> = BTreeMap::new();

	for Entry in walkdir::WalkDir::new(Source).follow_links(true) {
		let Ok(Entry) = Entry else {
			continue;
		};

		let Path = Entry.path();

		let Text = Path.to_string_lossy();

		let Normalised = Hosted::Path::Slash::Fn(&Text);

		if COMPILE_EXCLUDES.iter().any(|Each| Normalised.contains(*Each)) {
			continue;
		}

		if !Path.is_file()
			|| !Normalised.ends_with(COMPILE_PATTERN)
			|| Text.ends_with(".d.ts")
		{
			continue;
		}

		let Ok(Relative) = Path.strip_prefix(Source) else {
			continue;
		};

		let Relative = Hosted::Path::Slash::Fn(&Relative.to_string_lossy());

		if Relative.is_empty() || !Safe_Relative(&Relative) {
			return None;
		}

		let Bytes = std::fs::read(Path).ok()?;

		Found
			.insert(Relative, (Path.to_path_buf(), Rest_Cache::Digest(&Bytes)));
	}

	Some(
		Found
			.into_iter()
			.map(|(Relative, (Path, Digest))| (Relative, Path, Digest))
			.collect(),
	)
}

/// Whether `Out` contains only `.js` files that are among `Expected` or the
/// shared runtime helper (or does not exist yet); a tree with any other `.js`
/// is left to the existing path.
fn Pure(Out:&Path, Expected:&[String]) -> bool {
	if !Out.is_dir() {
		return true;
	}

	let mut Existing = Vec::new();

	if Collect_Js(Out, Out, &mut Existing).is_err() {
		return false;
	}

	let Expected:BTreeSet<&str> = Expected.iter().map(String::as_str).collect();

	Existing.iter().all(|Relative| {
		Expected.contains(Relative.as_str()) || Relative == RUNTIME_CHUNK
	})
}

/// Collect `.js` paths relative to `Root`, excluding `node_modules`, the same
/// way `CommonJsTree` collects them.
fn Collect_Js(
	Root:&Path,

	Directory:&Path,

	Out:&mut Vec<String>,
) -> std::io::Result<()> {
	for Entry in std::fs::read_dir(Directory)? {
		let Path = Entry?.path();

		if Path.is_dir() {
			if Path.file_name().and_then(|Each| Each.to_str())
				== Some("node_modules")
			{
				continue;
			}

			Collect_Js(Root, &Path, Out)?;
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("js")
		{
			if let Ok(Relative) = Path.strip_prefix(Root) {
				Out.push(Hosted::Path::Slash::Fn(&Relative.to_string_lossy()));
			}
		}
	}

	Ok(())
}

/// Digest of source relative paths and contents, the compile and conversion
/// options and the generator identity.
fn Fingerprint(Sources:&[(String, PathBuf, String)]) -> Option<String> {
	let Options = serde_json::to_string(
		&crate::Configuration::Request::Compiler::Struct::default(),
	)
	.ok()?;

	let mut Material = Vec::new();

	Material.extend_from_slice(b"land-rest-extension-tree-key/1\0");

	Material.extend_from_slice(Generator_Tag().as_bytes());

	Material.push(0);

	Material.extend_from_slice(Options.as_bytes());

	Material.push(0);

	Material.extend_from_slice(COMPILE_EXCLUDES.join("\0").as_bytes());

	Material.push(0);

	Material.extend_from_slice(COMPILE_PATTERN.as_bytes());

	Material.push(0);

	Material.extend_from_slice(CONVERSION_OPTIONS.as_bytes());

	Material.push(0);

	Material.extend_from_slice(&(Sources.len() as u64).to_be_bytes());

	for (Relative, _, Digest) in Sources {
		Material.extend_from_slice(&(Relative.len() as u64).to_be_bytes());

		Material.extend_from_slice(Relative.as_bytes());

		Material.extend_from_slice(Digest.as_bytes());

		Material.push(b'\n');
	}

	Some(Rest_Cache::Digest(&Material))
}

/// Generator identity for extension compile and CommonJS conversion.
fn Generator_Tag() -> &'static str {
	static CACHED:OnceLock<String> = OnceLock::new();

	CACHED
		.get_or_init(|| {
			let Workspace = std::env::current_dir()
				.ok()
				.and_then(|Cwd| Rest_Cache::Workspace_Root(&Cwd));

			let Lock = Workspace
				.as_deref()
				.and_then(|Root| std::fs::read(Root.join("Cargo.lock")).ok())
				.map(|Bytes| Rest_Cache::Digest(&Bytes))
				.unwrap_or_else(|| String::from("-"));

			let Part = |Relative:&str| -> String {
				Workspace
					.as_deref()
					.map(|Root| Tree_Tag(&Root.join(Relative)))
					.unwrap_or_else(|| String::from("-"))
			};

			let Compiler = Part("Element/Rest/Configuration/Source/Compiler");

			let Bundler = Part("Element/Rest/Configuration/Source/Bundler");

			let Stage =
				Part("Element/Rest/Configuration/Source/Configuration/Stage");

			let Request = Part(
				"Element/Rest/Configuration/Source/Configuration/Request/Compiler",
			);

			let Compile =
				Rest_Cache::Digest(include_str!("../Compile.rs").as_bytes());

			let Incremental =
				Rest_Cache::Digest(include_str!("Incremental.rs").as_bytes());

			let Cache = Rest_Cache::Digest(
				include_str!("../../../Build/Cache.rs").as_bytes(),
			);

			format!(
				"{TREE_FORMAT}\0crate={}\0lock={Lock}\0compiler={Compiler}\0\
				 bundler={Bundler}\0stage={Stage}\0request={Request}\0\
				 compile={Compile}\0incremental={Incremental}\0cache={Cache}",
				env!("CARGO_PKG_VERSION"),
			)
		})
		.as_str()
}

/// Digest of every `.rs` file under `Root`, skipping `Test`/`Tests` trees;
/// `-` when absent or empty.
fn Tree_Tag(Root:&Path) -> String {
	let mut Files = Vec::new();

	Collect_Sources(Root, Root, &mut Files);

	Files.sort();

	let mut Material = Vec::new();

	for Relative in &Files {
		let Ok(Bytes) = std::fs::read(Root.join(Relative)) else {
			continue;
		};

		Material.extend_from_slice(Relative.as_bytes());

		Material.push(0);

		Material.extend_from_slice(Rest_Cache::Digest(&Bytes).as_bytes());

		Material.push(b'\n');
	}

	if Material.is_empty() {
		String::from("-")
	} else {
		Rest_Cache::Digest(&Material)
	}
}

/// Collect `.rs` paths relative to `Root`, skipping `Test`/`Tests` trees.
fn Collect_Sources(Root:&Path, Directory:&Path, Out:&mut Vec<String>) {
	let Ok(Entries) = std::fs::read_dir(Directory) else {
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
			if let Ok(Relative) = Path.strip_prefix(Root) {
				Out.push(Hosted::Path::Slash::Fn(&Relative.to_string_lossy()));
			}
		}
	}
}

/// Encode sorted `(relative path, bytes)` pairs into the canonical archive
/// whose SHA-256 is the manifest's output digest.
pub(super) fn Encode(Files:&[(String, Vec<u8>)]) -> Vec<u8> {
	let mut Out = Vec::new();

	Out.extend_from_slice(MAGIC);

	Out.extend_from_slice(&(Files.len() as u32).to_le_bytes());

	for (Relative, Bytes) in Files {
		Out.extend_from_slice(&(Relative.len() as u32).to_le_bytes());

		Out.extend_from_slice(Relative.as_bytes());

		Out.extend_from_slice(&(Bytes.len() as u64).to_le_bytes());

		Out.extend_from_slice(Bytes);
	}

	Out
}

/// Decode a canonical archive, rejecting malformed, truncated or unsafe
/// contents.
pub(super) fn Decode(Bytes:&[u8]) -> Option<Vec<(String, Vec<u8>)>> {
	if !Bytes.starts_with(MAGIC) {
		return None;
	}

	let mut At = MAGIC.len();

	let Count = Read_U32(Bytes, &mut At)? as usize;

	if Count > 1_000_000 {
		return None;
	}

	let mut Files = Vec::with_capacity(Count);

	for _ in 0..Count {
		let Path_Len = Read_U32(Bytes, &mut At)? as usize;

		if Path_Len == 0 || Path_Len > 4096 {
			return None;
		}

		let End = At.checked_add(Path_Len)?;

		let Relative =
			std::str::from_utf8(Bytes.get(At..End)?).ok()?.to_string();

		At = End;

		if !Safe_Relative(&Relative) {
			return None;
		}

		let Data_Len = usize::try_from(Read_U64(Bytes, &mut At)?).ok()?;

		let End = At.checked_add(Data_Len)?;

		let Data = Bytes.get(At..End)?.to_vec();

		At = End;

		Files.push((Relative, Data));
	}

	if At != Bytes.len() {
		return None;
	}

	Some(Files)
}

/// Read a little-endian `u32`, advancing `At`.
fn Read_U32(Bytes:&[u8], At:&mut usize) -> Option<u32> {
	let End = (*At).checked_add(4)?;

	let Slice = Bytes.get(*At..End)?;

	*At = End;

	Some(u32::from_le_bytes([Slice[0], Slice[1], Slice[2], Slice[3]]))
}

/// Read a little-endian `u64`, advancing `At`.
fn Read_U64(Bytes:&[u8], At:&mut usize) -> Option<u64> {
	let End = (*At).checked_add(8)?;

	let Slice = Bytes.get(*At..End)?;

	*At = End;

	Some(u64::from_le_bytes([
		Slice[0], Slice[1], Slice[2], Slice[3], Slice[4], Slice[5], Slice[6],
		Slice[7],
	]))
}

/// Whether `Relative` is a safe forward-slash relative path: no root, no
/// parent/current segments, no backslash, drive colon or NUL.
fn Safe_Relative(Relative:&str) -> bool {
	if Relative.is_empty()
		|| Relative.starts_with('/')
		|| Relative.contains('\\')
		|| Relative.contains('\0')
	{
		return false;
	}

	Relative.split('/').all(|Part| {
		!Part.is_empty() && Part != "." && Part != ".." && !Part.contains(':')
	})
}
