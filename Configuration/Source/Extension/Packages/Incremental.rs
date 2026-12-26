//! # Extension::Packages::Incremental: content-addressed reuse for runtime
//! package placement
//!
//! ## Contract
//!
//! - `Place(Names, Destination, Aliases, Context) -> anyhow::Result<()>`: under
//!   `LAND_REACTOR_BUILD=1` (a cache context exists) fingerprint the dependency
//!   closure `Modules::Place::Fn` would place: the resolved package
//!   directories, every non-excluded file they contain (relative path and
//!   SHA-256), the names, the aliases, the exclusion patterns and the generator
//!   identity (format tag, crate version, host triple, best-effort workspace
//!   `Cargo.lock` and `Modules`/`Artifact` source digests plus the embedded
//!   `Packages.rs`, `Incremental.rs` and `Cache.rs` sources).
//! - `Plan::Session(Context)` opens a `Cache::Tree_Session` in the
//!   `extension-packages` namespace keyed by the destination relative to the
//!   cache target; the input digest covers the closure above.
//! - `Plan::Current()` encodes the expected placed files currently on disk and
//!   returns their SHA-256, or `None` when any expected file is missing,
//!   unreadable or differs from the source file it was copied from.
//! - `Plan::Restore(Archive)` decodes a verified tree object and writes only
//!   the expected placed paths atomically. An archive whose path set differs
//!   from the expected set, is malformed or carries an unsafe path answers
//!   `Ok(false)` so the caller places again; an output write failure is `Err`.
//! - After a real `Modules::Place::Fn` run, `Plan::Record(Session, Context)`
//!   records the canonical archive of the placed files only when every expected
//!   file exists with its source's digest; an incomplete or stale placement
//!   stays unrecorded for the next run to retry.
//! - `MUST` never change the placement result: a cache hit skips only the
//!   resolution and the copies; a missing or altered output is restored
//!   atomically from the object, and any mismatch falls back to the existing
//!   `Modules::Place::Fn` path.
//!
//! ## Limits
//!
//! - A hit still hashes every source file and every expected placed file to
//!   prove input and output identity; it saves resolution and copy writes, not
//!   the reads.
//! - Empty directories are not tracked: only files are archived and restored.
//! - Extra files or package directories already present in `Destination` that
//!   the closure does not produce are left untouched, exactly as the uncached
//!   placement leaves them; they are not part of the archive or its digest.
//! - Caching is skipped (the existing path runs unchanged) when a required
//!   dependency is missing, two resolved packages map to the same alias, a
//!   source file or path cannot be keyed safely, or the closure is empty.
//! - The generator digest is best effort: workspace source trees and
//!   `Cargo.lock` are hashed when present, and the three embedded sources are
//!   hashed always. An external change without a lockfile change is not
//!   observed.
//!
//! Because: placing the runtime packages is a pure copy of installed package
//! contents once the closure and aliases are fixed, so the placed file tree can
//! be reused and repaired by content without repeating resolution and copies.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
	sync::OnceLock,
};

use crate::Compiler::BuildCache::Cache as Rest_Cache;

/// Archive magic and format version. Bump it when the encoding changes.
const MAGIC:&[u8] = b"land-rest-extension-packages/1\0";

/// Generator format tag included in every fingerprint.
const PACKAGES_FORMAT:&str = "land-rest-extension-packages/1";

/// Manifest key namespace for placed package trees.
const NAMESPACE:&str = "extension-packages";

/// One placement's key, expected placed files and input fingerprint.
#[derive(Clone)]
pub(super) struct Plan {
	/// The `node_modules` destination the packages are placed under.
	pub(super) Destination:PathBuf,

	/// Expected placed files relative to `Destination` (sorted, forward
	/// slashes) mapped to the SHA-256 of the source file they are copied from.
	pub(super) Files:BTreeMap<String, String>,

	/// Number of resolved packages the closure places.
	pub(super) Packages:usize,

	/// Digest of the closure, sources, aliases, exclusions and generator.
	pub(super) Input:String,
}

impl Plan {
	/// Fingerprint one placement; `None` when it cannot be cached safely and
	/// the caller must keep the existing placement path.
	pub(super) fn Of(
		Names:&[String],

		Destination:&Path,

		Aliases:&[(String, String)],
	) -> Option<Self> {
		let Resolved = Resolve(Names, Aliases)?;

		if Resolved.is_empty() {
			return None;
		}

		let Patterns = crate::Modules::Exclusions::Fn();

		let mut Files:BTreeMap<String, String> = BTreeMap::new();

		for (Alias, Directory) in &Resolved {
			let mut Collected:Vec<(String, String)> = Vec::new();

			// Mirror `Artifact::Copy::Tree`: the root names the tree (and a
			// pnpm symlink root is followed), exclusions prune entries by their
			// relative path, directories are created and every other entry is
			// copied as a file.
			for Each in walkdir::WalkDir::new(Directory) {
				let Ok(Entry) = Each else {
					return None;
				};

				if Entry.depth() == 0 {
					continue;
				}

				let Relative = Entry.path().strip_prefix(Directory).ok()?;

				if Excluded(Relative, &Patterns) {
					continue;
				}

				if Entry.file_type().is_dir() {
					continue;
				}

				let Relative = Relative.to_string_lossy().replace('\\', "/");

				if Relative.is_empty() || !Safe_Relative(&Relative) {
					return None;
				}

				let Bytes = std::fs::read(Entry.path()).ok()?;

				Collected.push((Relative, Rest_Cache::Digest(&Bytes)));
			}

			for (Relative, Digest) in Collected {
				let Output = format!("{Alias}/{Relative}");

				if !Safe_Relative(&Output) {
					return None;
				}

				// Two packages must never write the same placed path; an
				// ambiguous overlap stays on the uncached placement path.
				if Files.insert(Output, Digest).is_some() {
					return None;
				}
			}
		}

		if Files.is_empty() {
			return None;
		}

		let Input = Fingerprint(Names, Aliases, &Patterns, &Files)?;

		Some(Self {
			Destination:Destination.to_path_buf(),

			Files,

			Packages:Resolved.len(),

			Input,
		})
	}

	/// Open this placement's cache session under the extension-packages
	/// namespace.
	pub(super) fn Session(
		&self,

		Context:&Rest_Cache::Context,
	) -> Option<Rest_Cache::Tree_Session> {
		Rest_Cache::Tree_Session::Of(
			Context,
			NAMESPACE,
			&self.Destination,
			&self.Input,
		)
	}

	/// Digest of the expected placed files currently on disk, or `None` when
	/// any expected file is missing, unreadable or differs from its source.
	pub(super) fn Current(&self) -> Option<String> {
		Archive_Of(&self.Destination, &self.Files)
			.map(|Bytes| Rest_Cache::Digest(&Bytes))
	}

	/// Restore only the expected placed paths from a verified archive; an
	/// invalid or mismatched archive answers `Ok(false)` so the caller places
	/// again.
	pub(super) fn Restore(&self, Archive:&[u8]) -> std::io::Result<bool> {
		let Some(Decoded) = Decode(Archive) else {
			return Ok(false);
		};

		let Placed:BTreeMap<String, Vec<u8>> = Decoded.into_iter().collect();

		if Placed.len() != self.Files.len()
			|| !self.Files.keys().all(|Key| Placed.contains_key(Key))
		{
			return Ok(false);
		}

		for (Relative, Bytes) in Placed {
			Rest_Cache::Write_File(&self.Destination.join(&Relative), &Bytes)?;
		}

		Ok(true)
	}

	/// Record the placed tree after a real placement when every expected file
	/// exists with its source's digest; best effort, an incomplete or stale
	/// placement stays unrecorded for the next run to retry.
	pub(super) fn Record(
		&self,

		Session:&Rest_Cache::Tree_Session,

		Context:&Rest_Cache::Context,
	) {
		match Archive_Of(&self.Destination, &self.Files) {
			Some(Archive) => {
				Session.Finish(&Archive);

				Rest_Cache::Trace(
					Context,
					&format!(
						"extension-packages recorded: {}",
						self.Destination.display()
					),
				);
			},

			None => {
				Rest_Cache::Trace(
					Context,
					&format!(
						"extension-packages not recorded (output incomplete \
						 or stale): {}",
						self.Destination.display()
					),
				);
			},
		}
	}
}

/// Place the closure through the content-addressed cache when it can be keyed,
/// otherwise run the existing placement unchanged.
pub(super) fn Place(
	Names:&[String],

	Destination:&Path,

	Aliases:&[(String, String)],

	Context:&Rest_Cache::Context,
) -> anyhow::Result<()> {
	let Planned = Plan::Of(Names, Destination, Aliases);

	let Session = Planned.as_ref().and_then(|Plan| Plan.Session(Context));

	let (Some(Plan), Some(Session)) = (Planned, Session) else {
		return crate::Modules::Place::Fn(Names, Destination, Aliases);
	};

	let Current = Plan.Current();

	let Summary = || {
		println!(
			"modules\t{} package(s) placed at {}, 0 missing, 0 failed",
			Plan.Packages,
			Destination.display()
		);
	};

	match Session.Begin(Current.as_deref()) {
		Rest_Cache::Decision::Hit => {
			Summary();

			return Ok(());
		},

		Rest_Cache::Decision::Restore(Bytes) => {
			match Plan.Restore(&Bytes) {
				Ok(true) => {
					Rest_Cache::Trace(
						Context,
						&format!(
							"extension-packages restored: {}",
							Destination.display()
						),
					);

					Summary();

					return Ok(());
				},

				Ok(false) => {
					Rest_Cache::Trace(
						Context,
						&format!(
							"extension-packages archive mismatch; placing: {}",
							Destination.display()
						),
					);
				},

				Err(Cause) => return Err(Cause.into()),
			}
		},

		Rest_Cache::Decision::Compile => {},
	}

	crate::Modules::Place::Fn(Names, Destination, Aliases)?;

	Plan.Record(&Session, Context);

	Ok(())
}

/// The canonical archive of the expected placed files under `Destination`, or
/// `None` when any is missing, unreadable or differs from its source digest.
fn Archive_Of(
	Destination:&Path,

	Files:&BTreeMap<String, String>,
) -> Option<Vec<u8>> {
	let mut Placed = Vec::with_capacity(Files.len());

	for (Relative, Expected) in Files {
		if !Safe_Relative(Relative) {
			return None;
		}

		let Bytes = std::fs::read(Destination.join(Relative)).ok()?;

		if Rest_Cache::Digest(&Bytes) != *Expected {
			return None;
		}

		Placed.push((Relative.clone(), Bytes));
	}

	Some(Encode(&Placed))
}

/// Resolve the dependency closure exactly as `Modules::Place::Fn` does,
/// returning `(alias, source directory)` per package; `None` when a required
/// dependency is missing, the closure is empty or two packages share an alias.
fn Resolve(
	Names:&[String],

	Aliases:&[(String, String)],
) -> Option<Vec<(String, PathBuf)>> {
	let Roots = Roots();

	let mut Resolved:Vec<(String, PathBuf)> = Vec::new();

	let mut Missing:Vec<String> = Vec::new();

	let mut Skipped:Vec<String> = Vec::new();

	let mut Queue:Vec<(String, Option<PathBuf>, bool)> =
		Names.iter().map(|Name| (Name.clone(), None, false)).collect();

	while let Some((Name, From, Optional)) = Queue.pop() {
		if Resolved.iter().any(|(Each, _)| Each == &Name)
			|| Missing.contains(&Name)
			|| (Optional && Skipped.contains(&Name))
		{
			continue;
		}

		let Directory = From
			.as_deref()
			.and_then(|Parent| crate::Modules::ResolveFrom::Fn(Parent, &Name))
			.or_else(|| {
				Roots
					.iter()
					.map(|Root| Root.join(&Name))
					.find(|Directory| Directory.join("package.json").is_file())
			});

		let Directory = match Directory {
			Some(Directory) => Directory,

			None => {
				if Optional {
					Skipped.push(Name);
				} else {
					Missing.push(Name);
				}

				continue;
			},
		};

		let RealDirectory = std::fs::canonicalize(&Directory)
			.unwrap_or_else(|_| Directory.clone());

		let Manifest = std::fs::read_to_string(Directory.join("package.json"))
			.ok()
			.and_then(|Raw| {
				serde_json::from_str::<serde_json::Value>(&Raw).ok()
			});

		if let Some(Parsed) = &Manifest {
			if Optional && !HostCompatible(Parsed) {
				Skipped.push(Name);

				continue;
			}

			for (Field, ChildOptional) in
				[("dependencies", false), ("optionalDependencies", true)]
			{
				if let Some(Map) =
					Parsed.get(Field).and_then(|Each| Each.as_object())
				{
					for Child in Map.keys() {
						if !Queue.iter().any(|(Each, ..)| Each == Child) {
							Queue.push((
								Child.clone(),
								Some(RealDirectory.clone()),
								ChildOptional,
							));
						}
					}
				}
			}
		}

		Resolved.push((Name, Directory));
	}

	if !Missing.is_empty() || Resolved.is_empty() {
		return None;
	}

	let mut Seen:BTreeSet<String> = BTreeSet::new();

	let mut Placed:Vec<(String, PathBuf)> = Vec::with_capacity(Resolved.len());

	for (Name, Directory) in Resolved {
		let Alias = Aliases
			.iter()
			.find(|(Package, _)| Package == &Name)
			.map(|(_, Alias)| Alias.clone())
			.unwrap_or_else(|| Name.clone());

		if Alias.is_empty()
			|| !Safe_Relative(&Alias)
			|| !Seen.insert(Alias.clone())
		{
			return None;
		}

		Placed.push((Alias, Directory));
	}

	Some(Placed)
}

/// The `node_modules` directories on the path from the working directory to
/// the filesystem root that exist, identical to `Modules::Roots::Fn`.
fn Roots() -> Vec<PathBuf> {
	let mut Roots:Vec<PathBuf> = Vec::new();

	let mut Cursor = std::env::current_dir().ok();

	while let Some(Directory) = Cursor {
		let NodeModules = Directory.join("node_modules");

		if NodeModules.is_dir() {
			Roots.push(NodeModules);
		}

		Cursor = Directory.parent().map(Path::to_path_buf);
	}

	Roots
}

/// Whether a package's `os`/`cpu`/`libc` constraints accept the host,
/// identical to `Modules::Place::HostCompatible`.
fn HostCompatible(Manifest:&serde_json::Value) -> bool {
	Constraint(Manifest, "os", HostPlatform())
		&& Constraint(Manifest, "cpu", HostArchitecture())
		&& Constraint(Manifest, "libc", HostLibc())
}

/// Node's package constraint rule: a positive list must match at least one
/// entry, and any `!`-prefixed entry that matches rejects the host.
fn Constraint(Manifest:&serde_json::Value, Field:&str, Host:&str) -> bool {
	let Some(List) = Manifest.get(Field).and_then(|Each| Each.as_array())
	else {
		return true;
	};

	let mut Positive = false;

	let mut Matched = false;

	for Each in List.iter().filter_map(|Each| Each.as_str()) {
		if let Some(Excluded) = Each.strip_prefix('!') {
			if Excluded == Host {
				return false;
			}
		} else {
			Positive = true;

			if Each == Host {
				Matched = true;
			}
		}
	}

	!Positive || Matched
}

/// `process.platform` spelling of the host OS.
fn HostPlatform() -> &'static str {
	match std::env::consts::OS {
		"windows" => "win32",

		"macos" => "darwin",

		Other => Other,
	}
}

/// `process.arch` spelling of the host CPU architecture.
fn HostArchitecture() -> &'static str {
	match std::env::consts::ARCH {
		"x86_64" => "x64",

		"aarch64" => "arm64",

		"x86" => "ia32",

		Other => Other,
	}
}

/// The C library an optional native package would link against.
fn HostLibc() -> &'static str {
	if cfg!(target_env = "musl") { "musl" } else { "glibc" }
}

/// Whether a relative path carries a declared exclusion, identical to
/// `Artifact::Copy::Excluded::Fn`.
fn Excluded(Relative:&Path, Patterns:&[String]) -> bool {
	let Text = Relative.to_string_lossy().replace('\\', "/");

	Patterns.iter().any(|Each| {
		if Each.is_empty() {
			return false;
		}

		if let Some(Extension) = Each.strip_prefix("*.") {
			return Relative.file_name().is_some_and(|Name| {
				Name.to_string_lossy().ends_with(&format!(".{Extension}"))
			});
		}

		if let Some(Segment) = Each.strip_suffix('/') {
			return Relative
				.components()
				.any(|Part| Part.as_os_str() == Segment);
		}

		Text.contains(Each.as_str())
	})
}

/// Digest of the closure's output file list and source digests, the names,
/// aliases, exclusion patterns, host and generator identity.
fn Fingerprint(
	Names:&[String],

	Aliases:&[(String, String)],

	Patterns:&[String],

	Files:&BTreeMap<String, String>,
) -> Option<String> {
	let Host = format!(
		"{}/{}/{}",
		std::env::consts::OS,
		std::env::consts::ARCH,
		HostLibc(),
	);

	let mut Material = Vec::new();

	Material.extend_from_slice(b"land-rest-extension-packages-key/1\0");

	Material.extend_from_slice(Generator_Tag().as_bytes());

	Material.push(0);

	Material.extend_from_slice(Host.as_bytes());

	Material.push(0);

	Material.extend_from_slice(&(Names.len() as u64).to_be_bytes());

	for Name in Names {
		Material.extend_from_slice(&(Name.len() as u64).to_be_bytes());

		Material.extend_from_slice(Name.as_bytes());
	}

	Material.extend_from_slice(&(Aliases.len() as u64).to_be_bytes());

	for (Package, Alias) in Aliases {
		Material.extend_from_slice(&(Package.len() as u64).to_be_bytes());

		Material.extend_from_slice(Package.as_bytes());

		Material.extend_from_slice(&(Alias.len() as u64).to_be_bytes());

		Material.extend_from_slice(Alias.as_bytes());
	}

	Material.extend_from_slice(&(Patterns.len() as u64).to_be_bytes());

	for Pattern in Patterns {
		Material.extend_from_slice(&(Pattern.len() as u64).to_be_bytes());

		Material.extend_from_slice(Pattern.as_bytes());
	}

	Material.extend_from_slice(&(Files.len() as u64).to_be_bytes());

	for (Relative, Digest) in Files {
		Material.extend_from_slice(&(Relative.len() as u64).to_be_bytes());

		Material.extend_from_slice(Relative.as_bytes());

		Material.extend_from_slice(Digest.as_bytes());

		Material.push(b'\n');
	}

	Some(Rest_Cache::Digest(&Material))
}

/// Generator identity for runtime package placement.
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

			let Modules = Part("Element/Rest/Configuration/Source/Modules");

			let Artifact = Part("Element/Rest/Configuration/Source/Artifact");

			let Packages =
				Rest_Cache::Digest(include_str!("../Packages.rs").as_bytes());

			let Incremental =
				Rest_Cache::Digest(include_str!("Incremental.rs").as_bytes());

			let Cache = Rest_Cache::Digest(
				include_str!("../../../Build/Cache.rs").as_bytes(),
			);

			format!(
				"{PACKAGES_FORMAT}\0crate={}\0lock={Lock}\0modules={Modules}\0\
				 artifact={Artifact}\0packages={Packages}\0\
				 incremental={Incremental}\0cache={Cache}",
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
				Out.push(Relative.to_string_lossy().replace('\\', "/"));
			}
		}
	}
}

/// Encode sorted `(relative path, bytes)` pairs into the canonical archive
/// whose SHA-256 is the manifest's output digest.
fn Encode(Files:&[(String, Vec<u8>)]) -> Vec<u8> {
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
fn Decode(Bytes:&[u8]) -> Option<Vec<(String, Vec<u8>)>> {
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

		let Data_Len = Read_U64(Bytes, &mut At)?;

		let Data_Len = usize::try_from(Data_Len).ok()?;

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
