//! # Extension::Packages::Incremental: content-addressed reuse for runtime package placement
//!
//! ## Contract
//!
//! - `Place(Requirements, Root, Aliases, Context) -> anyhow::Result<()>`: under
//!   `LAND_REACTOR_BUILD=1` (a cache context exists) resolve the dependency
//!   closure once through `Modules::Place::Plan` and fingerprint it: every
//!   resolved package copy's target relative to the extensions root `Root`, its
//!   placed name, real package name and version, the installed package
//!   directories, every non-excluded file they contain (relative path and
//!   SHA-256), the requirements (name, range and scope), the aliases, the
//!   exclusion patterns and the generator identity (format tag, best-effort
//!   workspace `Cargo.lock` and `Modules`/`Artifact` source digests plus the
//!   embedded `Packages.rs`, `Incremental.rs` and `Cache.rs` sources; the Rest
//!   package version is not part of it, so a package-version bump alone keeps
//!   warm placements). A cache miss publishes that same resolved closure
//!   through `Modules::Place::Publish` instead of resolving it again.
//! - `Plan::Of(Requirements, Root, Aliases) -> (Option<Plan>, Resolved)`:
//!   returns both the key and the closure it was built from; the closure is the
//!   one `Modules::Place::Scoped` would publish, and `None` in the first slot
//!   means the closure is published through the ordinary path unchanged.
//! - `Plan::Session(Context)` opens a `Cache::Tree_Session` in the
//!   `extension-packages` namespace keyed by the extensions root relative to
//!   the cache target; the input digest covers the closure above.
//! - `Plan::Current()` encodes the expected placed files currently on disk and
//!   returns their SHA-256, or `None` when any expected file is missing,
//!   unreadable or differs from the source file it was copied from.
//! - `Plan::Restore(Archive)` decodes a verified tree object and writes only
//!   the expected placed paths atomically. An archive whose path set differs
//!   from the expected set, is malformed or carries an unsafe path answers
//!   `Ok(false)` so the caller places again; an output write failure is `Err`.
//! - After a real `Modules::Place::Publish` run, `Plan::Record(Session,
//!   Context)` records the canonical archive of the placed files only when
//!   every expected file exists with its source's digest; an incomplete or
//!   stale placement stays unrecorded for the next run to retry.
//! - `MUST` never change the placement result: a cache hit skips only the
//!   resolution and the copies; a missing or altered output is restored
//!   atomically from the object, and any mismatch publishes the already
//!   resolved closure through the ordinary path.
//!
//! ## Limits
//!
//! - A hit still hashes every source file and every expected placed file to
//!   prove input and output identity; it saves resolution and copy writes, not
//!   the reads.
//! - Empty directories are not tracked: only files are archived and restored.
//! - Extra files or package directories already present under `Root` that the
//!   closure does not produce are left untouched, exactly as the uncached
//!   placement leaves them; they are not part of the archive or its digest.
//! - Caching is skipped (the existing path runs unchanged) when a required
//!   dependency is missing, two resolved packages map to the same destination
//!   (an alias collision or conflicting scoped copy), a source file or path
//!   cannot be keyed safely, or the closure is empty.
//! - The generator digest hashes the workspace `Modules`/`Artifact` source
//!   trees: an absent tree tags `-`, while a present tree whose directory,
//!   entry, metadata or file cannot be read refuses the key (`None`).
//!   `Cargo.lock` remains best-effort, and the three embedded sources are
//!   hashed always. An external change without a lockfile change is not
//!   observed.
//!
//! Because: placing the runtime packages is a pure copy of installed package
//! contents once the closure and aliases are fixed, so the placed file tree can
//! be reused and repaired by content without repeating resolution and copies.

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
const MAGIC: &[u8] = b"land-rest-extension-packages/1\0";

/// Generator format tag included in every fingerprint. Version 5 keys the
/// range-aware, nested and scoped placement layout plus facade unwrapping,
/// runtime TypeScript `*.d.ts` retention, per-extension copies of packages
/// that load the extension API (`vscode`), and the resolved-closure metadata
/// (destination, placed name, real package and version) in the input digest.
const PACKAGES_FORMAT: &str = "land-rest-extension-packages/6";

/// Manifest key namespace for placed package trees.
const NAMESPACE: &str = "extension-packages";

/// Generator format tag already carries the semantic placement version; bump
/// it (not the Rest package version) when placement semantics change.

/// One placement's key, expected placed files and input fingerprint.
#[derive(Clone)]
pub(super) struct Plan {
	/// The extensions root the placed files are relative to (`Root`, the
	/// directory containing `node_modules` and each scoped extension).
	pub(super) Destination: PathBuf,

	/// Expected placed files relative to `Destination` (sorted, forward
	/// slashes) mapped to the SHA-256 of the source file they are copied from.
	pub(super) Files: BBTreeMap<String, String>,

	/// Number of resolved packages the closure places.
	pub(super) Packages: usize,

	/// Digest of the closure, sources, aliases, exclusions and generator.
	pub(super) Input: String,
}

impl Plan {
	/// Fingerprint one placement and return the resolved closure it was built
	/// from, so a cache miss publishes that same closure instead of resolving
	/// it a second time. `None` in the first slot means the placement cannot
	/// be cached safely and the caller publishes the returned closure through
	/// the ordinary path.
	pub(super) fn Of(
		Requirements: &[crate::Modules::Place::Requirement],

		Root: &Path,

		Aliases: &[(String, String)],
	) -> (Option<Self>, crate::Modules::Place::Resolved) {
		let Resolved = crate::Modules::Place::Plan(
			Requirements,
			&Root.join("node_modules"),
			Some(Root),
			Aliases,
		);

		let Planned = Self::Build(&Resolved, Root, Requirements, Aliases);

		(Planned, Resolved)
	}

	/// Build the key and expected file map from one resolved closure; `None`
	/// when it cannot be cached safely.
	fn Build(
		Resolved: &crate::Modules::Place::Resolved,

		Root: &Path,

		Requirements: &[crate::Modules::Place::Requirement],

		Aliases: &[(String, String)],
	) -> Option<Self> {
		if Resolved.Ambiguous
			|| !Resolved.Missing.is_empty()
			|| Resolved.Packages.is_empty()
		{
			return None;
		}

		let mut Files: BBTreeMap<String, String> = BBTreeMap::new();

		let mut Patterns: BBTreeSet<String> = BBTreeSet::new();

		for Placement in &Resolved.Packages {
			// Exclusions are per placed package: a TypeScript compiler
			// distribution keeps its runtime `*.d.ts` library files.
			let Own = crate::Modules::Exclusions::Fn(&Placement.Package);

			Patterns.extend(Own.iter().cloned());

			let Target = Placement.Target.strip_prefix(Root).ok()?;

			let Prefix = Spatial::Path::Slash::Fn(&Target.to_string_lossy());

			if Prefix.is_empty() || !Tree_Archive::Safe_Relative(&Prefix) {
				return None;
			}

			let mut Collected: Vec<(String, String)> = Vec::new();

			// Mirror `Artifact::Copy::Tree`: the root names the tree (and a
			// pnpm symlink root is followed), exclusions prune entries by their
			// relative path, directories are created and every other entry is
			// copied as a file.
			for Each in walkdir::WalkDir::new(&Placement.Directory) {
				let Ok(Entry) = Each else {
					return None;
				};

				if Entry.depth() == 0 {
					continue;
				}

				let Relative =
					Entry.path().strip_prefix(&Placement.Directory).ok()?;

				if crate::Modules::Exclusions::Matches(Relative, &Own) {
					continue;
				}

				if Entry.file_type().is_dir() {
					continue;
				}

				let Relative =
					Spatial::Path::Slash::Fn(&Relative.to_string_lossy());

				if Relative.is_empty()
					|| !Tree_Archive::Safe_Relative(&Relative)
				{
					return None;
				}

				Collected.push((
					Relative,
					Hosted::Digest::Stream::Read(Entry.path()).ok()?.0,
				));
			}

			for (Relative, Digest) in Collected {
				let Output = format!("{Prefix}/{Relative}");

				if !Tree_Archive::Safe_Relative(&Output) {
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

		let Patterns: Vec<String> = Patterns.into_iter().collect();

		let Closure: Vec<(String, String, String, String)> = Resolved
			.Packages
			.iter()
			.map(|Placement| {
				(
					Placement
						.Target
						.strip_prefix(Root)
						.map(|Target| {
							Spatial::Path::Slash::Fn(&Target.to_string_lossy())
						})
						.unwrap_or_default(),
					Placement.Name.clone(),
					Placement.Package.clone(),
					Placement.Version.clone().unwrap_or_default(),
				)
			})
			.collect();

		let Input =
			Fingerprint(Requirements, Aliases, &Patterns, &Files, &Closure)?;

		Some(Self {
			Destination: Root.to_path_buf(),

			Files,

			Packages: Resolved.Packages.len(),

			Input,
		})
	}

	/// Open this placement's cache session under the extension-packages
	/// namespace.
	pub(super) fn Session(
		&self,

		Context: &Rest_Cache::Context,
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
	pub(super) fn Restore(&self, Archive: &[u8]) -> std::io::Result<bool> {
		let Some(Decoded) = Tree_Archive::Decode(MAGIC, Archive) else {
			return Ok(false);
		};

		let Placed: BBTreeMap<String, Vec<u8>> = Decoded.into_iter().collect();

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

		Session: &Rest_Cache::Tree_Session,

		Context: &Rest_Cache::Context,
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
	Requirements: &[crate::Modules::Place::Requirement],

	Root: &Path,

	Aliases: &[(String, String)],

	Context: &Rest_Cache::Context,
) -> anyhow::Result<()> {
	let (Planned, Resolved) = Plan::Of(Requirements, Root, Aliases);

	let Session = Planned.as_ref().and_then(|Plan| Plan.Session(Context));

	let Destination = Root.join("node_modules");

	let (Some(Plan), Some(Session)) = (Planned, Session) else {
		return crate::Modules::Place::Publish(Resolved, &Destination);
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

	crate::Modules::Place::Publish(Resolved, &Destination)?;

	Plan.Record(&Session, Context);

	Ok(())
}

/// The canonical archive of the expected placed files under `Destination`, or
/// `None` when any is missing, unreadable or differs from its source digest.
fn Archive_Of(
	Destination: &Path,

	Files: &BBTreeMap<String, String>,
) -> Option<Vec<u8>> {
	let mut Placed = Vec::with_capacity(Files.len());

	for (Relative, Expected) in Files {
		if !Tree_Archive::Safe_Relative(Relative) {
			return None;
		}

		let Bytes = Hosted::File::Reads::Bytes::Fn(&Destination.join(Relative)).ok()?;

		if Rest_Cache::Digest(&Bytes) != *Expected {
			return None;
		}

		Placed.push((Relative.clone(), Bytes));
	}

	Some(Tree_Archive::Encode(MAGIC, &Placed))
}

/// Digest of the resolved closure (destination, placed name, real package and
/// version), the output file list and source digests, the requirements (name,
/// range and scope), aliases, exclusion patterns, host and generator identity.
fn Fingerprint(
	Requirements: &[crate::Modules::Place::Requirement],

	Aliases: &[(String, String)],

	Patterns: &[String],

	Files: &BBTreeMap<String, String>,

	Closure: &[(String, String, String, String)],
) -> Option<String> {
	let Host = format!(
		"{}/{}/{}",
		crate::Modules::Host_Platform::OS(),
		crate::Modules::Host_Platform::Architecture(),
		crate::Modules::Host_Platform::Libc(),
	);

	let mut Material = Vec::new();

	Material.extend_from_slice(b"land-rest-extension-packages-key/");

	Material.extend_from_slice(PACKAGES_FORMAT.as_bytes());

	Material.push(0);

	let Generator = Generator_Tag()?;

	Material.extend_from_slice(Generator.as_bytes());

	Material.push(0);

	Material.extend_from_slice(Host.as_bytes());

	Material.push(0);

	Material.extend_from_slice(&(Requirements.len() as u64).to_be_bytes());

	for Requirement in Requirements {
		for Text in [
			Some(Requirement.Name.as_str()),
			Some(Requirement.Range.as_str()),
			Requirement.Scope.as_deref(),
		] {
			match Text {
				Some(Text) => {
					Material.push(1);

					Material
						.extend_from_slice(&(Text.len() as u64).to_be_bytes());

					Material.extend_from_slice(Text.as_bytes());
				},

				None => Material.push(0),
			}
		}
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

	Material.extend_from_slice(&(Closure.len() as u64).to_be_bytes());

	for (Target, Name, Package, Version) in Closure {
		for Text in [Target, Name, Package, Version] {
			Material.extend_from_slice(&(Text.len() as u64).to_be_bytes());

			Material.extend_from_slice(Text.as_bytes());
		}
	}

	Some(Rest_Cache::Digest(&Material))
}

/// Generator identity for runtime package placement.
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

			let Modules = Part("Element/Rest/Configuration/Source/Modules")?;

			let Artifact = Part("Element/Rest/Configuration/Source/Artifact")?;

			let Packages =
				Rest_Cache::Digest(include_str!("../Packages.rs").as_bytes());

			let Incremental =
				Rest_Cache::Digest(include_str!("Incremental.rs").as_bytes());

			let Cache = Rest_Cache::Digest(
				include_str!("../../../Build/Cache.rs").as_bytes(),
			);

			Some(format!(
				"{PACKAGES_FORMAT}\0lock={Lock}\0modules={Modules}\0\
				 artifact={Artifact}\0packages={Packages}\0\
				 incremental={Incremental}\0cache={Cache}"
			))
		})
		.as_deref()
}
