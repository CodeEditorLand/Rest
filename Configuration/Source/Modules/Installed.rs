//! # Modules::Installed: the installed package catalogue
//!
//! ## Contract
//!
//! - `Candidate`: one installed package directory with its manifest, canonical
//!   identity and whether it is a workspace-root link.
//! - `Candidate_At(&Path, bool) -> Option<Candidate>`: read one installed
//!   package, or `None` when the directory has no `package.json`.
//! - `Catalog::New(<node_modules roots>)`: index the workspace-root links and
//!   the pnpm `.pnpm` virtual-store entries of every root once; `Of(<name>)`
//!   lazily lists every installed candidate for that name (root links first,
//!   then virtual-store entries sorted by store directory name), each
//!   canonical directory once.
//! - `Store_Name(<entry>) -> Option<String>`: decode a pnpm virtual-store entry
//!   directory name (`@scope+name@1.2.3_peer@4.5.6` -> `@scope/name`).
//!
//! ## Limits
//!
//! - Only the roots and `.pnpm` directories handed to `Catalog::New` are
//!   searched; no network, lockfile or registry lookup happens here.
//! - A candidate's manifest is read from the installed directory as found; the
//!   canonical path is only its identity, so a workspace link's contents are
//!   read through the link.

use serde_json::Value;
use std::{
	collections::BTreeMap,
	path::PathBuf,
};

/// One installed candidate for a package name.
#[derive(Clone)]
pub(crate) struct Candidate {

	/// The installed directory as found (a workspace-root link is followed by
	/// the copy, not by this path).
	pub(crate) Directory:PathBuf,

	/// The canonical package directory, the identity of one installed
	/// version.
	pub(crate) RealDirectory:PathBuf,

	/// The manifest's declared version, when any.
	pub(crate) Version:Option<String>,

	/// The parsed manifest, when readable and valid JSON.
	pub(crate) Manifest:Option<Value>,

	/// Whether the candidate is the direct `<root>/<name>` link.
	pub(crate) Root:bool,
}

/// The installed packages visible through the workspace roots and their pnpm
/// virtual stores, indexed lazily by package name.
pub(crate) struct Catalog {

	Roots:Vec<PathBuf>,

	Entries:BTreeMap<String, Vec<Candidate>>,

	Virtual:BTreeMap<String, Vec<PathBuf>>,
}

impl Catalog {

	/// Index the workspace-root links and `.pnpm` virtual-store entries of
	/// `Roots`; candidates are read lazily per package name.
	pub(crate) fn New(Roots:Vec<PathBuf>) -> Self {
		let mut Virtual:BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();

		for Root in &Roots {
			let Store = Root.join(".pnpm");

			let Ok(Entries) = std::fs::read_dir(&Store) else {
				continue;
			};

			let mut Names:Vec<(String, String)> = Vec::new();

			for Entry in Entries.flatten() {
				let EntryName = Entry.file_name().to_string_lossy().to_string();

				if let Some(Name) = Store_Name(&EntryName) {
					Names.push((Name, EntryName));
				}
			}

			Names.sort();

			for (Name, EntryName) in Names {
				let Directory =
					Store.join(&EntryName).join("node_modules").join(&Name);

				if Directory.join("package.json").is_file() {
					Virtual.entry(Name).or_default().push(Directory);
				}
			}
		}

		Self { Roots, Entries:BTreeMap::new(), Virtual }
	}

	/// Every installed candidate for `Name`: the workspace-root links first,
	/// then the pnpm virtual-store entries for that package name.
	pub(crate) fn Of(&mut self, Name:&str) -> &[Candidate] {
		if !self.Entries.contains_key(Name) {
			let mut Candidates:Vec<Candidate> = Vec::new();

			let mut Seen:Vec<PathBuf> = Vec::new();

			for Root in &self.Roots {
				Push_Candidate(
					Root.join(Name),

					true,

					&mut Seen,

					&mut Candidates,
				);
			}

			let Directories =
				self.Virtual.get(Name).cloned().unwrap_or_default();

			for Directory in Directories {
				Push_Candidate(Directory, false, &mut Seen, &mut Candidates);
			}

			self.Entries.insert(Name.to_string(), Candidates);
		}

		self.Entries.get(Name).map(Vec::as_slice).unwrap_or(&[])
	}
}

/// The package name encoded in a pnpm virtual-store entry directory name
/// (`@scope+name@1.2.3_peer@4.5.6` -> `@scope/name`).
pub(crate) fn Store_Name(Entry:&str) -> Option<String> {

	let At = match Entry.strip_prefix('@') {
		Some(Rest) => 1 + Rest.find('@')?,

		None => Entry.find('@')?,
	};

	let Encoded = &Entry[..At];

	if Encoded.is_empty() || Encoded == "@" {
		return None;
	}

	Some(Encoded.replace('+', "/"))
}

/// Read one installed candidate, or `None` when the directory is not a
/// package.
pub(crate) fn Candidate_At(Directory:PathBuf, Root:bool) -> Option<Candidate> {

	if !Directory.join("package.json").is_file() {
		return None;
	}

	let RealDirectory =
		std::fs::canonicalize(&Directory).unwrap_or_else(|_| Directory.clone());

	let Manifest = crate::Modules::Manifest::Read_At(&Directory);

	let Version =
		Manifest.as_ref().and_then(crate::Modules::Manifest::Version);

	Some(Candidate { Directory, RealDirectory, Version, Manifest, Root })
}

/// Append one candidate unless its canonical package directory is already
/// listed.
fn Push_Candidate(
	Directory:PathBuf,

	Root:bool,

	Seen:&mut Vec<PathBuf>,

	Candidates:&mut Vec<Candidate>,
) {

	let Some(Candidate) = Candidate_At(Directory, Root) else {
		return;
	};

	if Seen.iter().any(|Each| Each == &Candidate.RealDirectory) {
		return;
	}

	Seen.push(Candidate.RealDirectory.clone());

	Candidates.push(Candidate);
}
