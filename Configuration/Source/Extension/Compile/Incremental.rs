//! # Extension::Compile::Incremental: content-addressed reuse for extension output trees
//!
//! ## Contract
//!
//! - `Plan::Of(Source, Out) -> Option<Plan>`: fingerprint every `.ts` file the
//!   extension compile walk selects (the same `node_modules`, `.d.ts` and
//!   `/test/` exclusions, following symlinks), the effective compile options,
//!   the CommonJS conversion options and the generator identity (format tag,
//!   best-effort workspace `Cargo.lock` and compiler, bundler, stage, request
//!   and cache source digests; the Rest package version is not part of it, so a
//!   package-version bump alone keeps warm trees; an absent tree tags `-` and
//!   an unreadable one refuses the key). `None` when the tree cannot be keyed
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
//! - The generator digest hashes the compiler, bundler, stage, request and
//!   cache source trees from the workspace: an absent tree tags `-`, while a
//!   present tree whose directory, entry, metadata or file cannot be read
//!   refuses the key (`None`). `Cargo.lock` remains best-effort and covers
//!   external OXC/Rolldown version changes; the two extension compile sources
//!   are embedded with `include_str!`. An external dependency change without a
//!   lockfile change is not observed.
//!
//! Because: compiling an extension is only worth skipping when the final
//! CommonJS tree on disk is the one the current sources and options produce;
//! the tree object records that final state, not the intermediate ESM emit.

use std::{
	path::{Path, PathBuf},
	sync::OnceLock,
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::{
	Compiler::BuildCache::Cache as Rest_Cache,
	Extension::Tree_Archive,
};

/// Archive magic and format version. Bump it when the encoding changes.
const MAGIC: &[u8] = b"land-rest-extension-tree/1\0";

/// Generator format tag included in every fingerprint; bump when the
/// generator key material changes.
const TREE_FORMAT: &str = "land-rest-extension-tree/2";

/// Manifest key namespace for extension output trees.
const NAMESPACE: &str = "extension-tree";

/// The compile walk's exclusions, identical to `Extension::Compile::Fn`:
/// the request there excludes `node_modules`, `.d.ts`, `/test/` and the
/// `test-all.ts` test harness, so the cache must exclude the same four or a
/// tree that contains `test-all.ts` (TypeScript language features) would
/// expect an output the compiler never emits.
const COMPILE_EXCLUDES: [&str; 4] =
	["node_modules", ".d.ts", "/test/", "test-all.ts"];

/// The compile walk's suffix, identical to `Compile::Struct::default`.
const COMPILE_PATTERN: &str = ".ts";

/// Rolldown's shared interop helper, emitted beside preserved modules when any
/// module needs it; allowed in a pure tree and archived when present.
const RUNTIME_CHUNK: &str = "_virtual/_rolldown/runtime.js";

/// The CommonJS conversion options in `CommonJsTree`; bump when any Rolldown
/// option there changes.
const CONVERSION_OPTIONS: &str = "rolldown:cjs:node:preserve-modules:\
	external-bare:no-minify:no-treeshake:no-sourcemap:no-alias:no-define:\
	no-banner:no-keepnames:no-codesplit:external-json";

/// One extension output tree's key, expected outputs and input fingerprint.
#[derive(Clone)]
pub(super) struct Plan {
	/// The output directory (`out/` or `client/out/`).
	pub(super) Out: PathBuf,

	/// Expected compiled outputs relative to `Out`, sorted, forward slashes.
	pub(super) Expected: Vec<String>,

	/// Digest of sources, options and generator identity.
	Input: String,
}

impl Plan {
	/// Fingerprint one per-file extension output tree; `None` when it cannot
	/// be cached safely and the caller must keep the existing path.
	pub(super) fn Of(Source: &Path, Out: &Path) -> Option<Self> {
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
			Out: Out.to_path_buf(),
			Expected,
			Input: Fingerprint(&Sources)?,
		})
	}

	/// Open this tree's cache session under the extension-tree namespace.
	pub(super) fn Session(
		&self,

		Context: &Rest_Cache::Context,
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
	pub(super) fn Restore(&self, Archive: &[u8]) -> std::io::Result<bool> {
		let Some(Files) = Tree_Archive::Decode(MAGIC, Archive) else {
			return Ok(false);
		};

		let Expected: BBTreeSet<&str> =
			self.Expected.iter().map(String::as_str).collect();

		// The archive holds every source-derived output plus, when Rolldown
		// emitted it, the shared runtime helper. Anything else (including a
		// duplicate) is foreign and must not be written.
		let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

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
pub(super) fn Archive_Of(Out: &Path, Expected: &[String]) -> Option<Vec<u8>> {
	let mut Files = Vec::with_capacity(Expected.len() + 1);

	for Relative in Expected {
		if !Tree_Archive::Safe_Relative(Relative) {
			return None;
		}

		let Bytes = Hosted::File::Reads::Bytes::Fn(&Out.join(Relative)).ok()?;

		Files.push((Relative.clone(), Bytes));
	}

	// The helper is not derived from a `.ts` source, so it is not in
	// `Expected`; include it whenever it is present so a cache restore writes
	// it back beside the modules that require it.
	if !Expected.iter().any(|Each| Each == RUNTIME_CHUNK) {
		let Runtime = Out.join(RUNTIME_CHUNK);

		if Runtime.is_file() {
			Files.push((
				RUNTIME_CHUNK.to_string(),
				Hosted::File::Reads::Bytes::Fn(&Runtime).ok()?,
			));
		}
	}

	Files.sort_by(|A, B| A.0.cmp(&B.0));

	Some(Tree_Archive::Encode(MAGIC, &Files))
}

/// The `.ts` files the extension compile walk would select: `(relative path,
/// absolute-or-rooted path, content digest)`, sorted by relative path.
fn Sources_Of(Source: &Path) -> Option<Vec<(String, PathBuf, String)>> {
	let mut Found: BBTreeMap<String, (PathBuf, String)> = BBTreeMap::new();

	for Entry in walkdir::WalkDir::new(Source).follow_links(true) {
		let Ok(Entry) = Entry else {
			continue;
		};

		let Path = Entry.path();

		let Text = Path.to_string_lossy();

		let Normalised = Spatial::Path::Slash::Fn(&Text);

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

		let Relative = Spatial::Path::Slash::Fn(&Relative.to_string_lossy());

		if Relative.is_empty() || !Tree_Archive::Safe_Relative(&Relative) {
			return None;
		}

		let (SHA256, _) = Hosted::Digest::Stream::Read(Path).ok()?;

		Found.insert(Relative, (Path.to_path_buf(), SHA256));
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
fn Pure(Out: &Path, Expected: &[String]) -> bool {
	if !Out.is_dir() {
		return true;
	}

	let mut Existing = Vec::new();

	if Collect_Js(Out, Out, &mut Existing).is_err() {
		return false;
	}

	let Expected: BBTreeSet<&str> =
		Expected.iter().map(String::as_str).collect();

	Existing.iter().all(|Relative| {
		Expected.contains(Relative.as_str()) || Relative == RUNTIME_CHUNK
	})
}

/// Collect `.js` paths relative to `Root`, excluding `node_modules`, the same
/// way `CommonJsTree` collects them.
fn Collect_Js(
	Root: &Path,

	Directory: &Path,

	Out: &mut Vec<String>,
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
				Out.push(Spatial::Path::Slash::Fn(&Relative.to_string_lossy()));
			}
		}
	}

	Ok(())
}

/// Digest of source relative paths and contents, the compile and conversion
/// options and the generator identity.
fn Fingerprint(Sources: &[(String, PathBuf, String)]) -> Option<String> {
	let Options = serde_json::to_string(
		&crate::Configuration::Request::Compiler::RequestCompilerRow::default(),
	)
	.ok()?;

	let mut Material = Vec::new();

	Material.extend_from_slice(b"land-rest-extension-tree-key/1\0");

	let Generator = Generator_Tag()?;

	Material.extend_from_slice(Generator.as_bytes());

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
pub(super) fn Generator_Tag() -> Option<&'static str> {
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

			let Part = |Relative: &str| -> Option<String> {
				match Workspace.as_deref() {
					Some(Root) => Tree_Archive::Tag(&Root.join(Relative)).ok(),

					None => Some(String::from("-")),
				}
			};

			let Compiler = Part("Element/Rest/Configuration/Source/Compiler")?;

			let Bundler = Part("Element/Rest/Configuration/Source/Bundler")?;

			let Stage =
				Part("Element/Rest/Configuration/Source/Configuration/Stage")?;

			let Request = Part(
				"Element/Rest/Configuration/Source/Configuration/Request/Compiler",
			)?;

			let Compile =
				Rest_Cache::Digest(include_str!("../Compile.rs").as_bytes());

			let Incremental =
				Rest_Cache::Digest(include_str!("Incremental.rs").as_bytes());

			let Cache = Rest_Cache::Digest(
				include_str!("../../../Build/Cache.rs").as_bytes(),
			);

			Some(format!(
				"{TREE_FORMAT}\0lock={Lock}\0compiler={Compiler}\0\
				 bundler={Bundler}\0stage={Stage}\0request={Request}\0\
				 compile={Compile}\0incremental={Incremental}\0cache={Cache}"
			))
		})
		.as_deref()
}
