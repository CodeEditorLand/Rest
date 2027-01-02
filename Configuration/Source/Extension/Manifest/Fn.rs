//! # Extension::Manifest::Fn: derive and write the extension manifest
//!
//! ## Contract
//!
//! - `Fn(&Layout::RestLayoutRow) -> Result<()>`: scans the built-in extension
//!   root and the user roots (`~/.land`, `~/.fiddee`, `~/.vscode`), resolves
//!   `package.nls.json` placeholders, keeps the first extension for each id,
//!   and writes `<Target>/extensions.manifest.json` with the extensions sorted
//!   by id and paths slash-normalised, with a printed count. Every row carries
//!   only `builtin`, `id`, `path` and the `Land.ExtensionManifest/1`
//!   `normalized` typed row from `Hosted::ExtensionManifest`; the raw
//!   `package.json` `manifest` value is not a cross-Element boundary.
//! - `MUST` keep the first root's id: a later root cannot displace an id
//!   already seen (mechanism: `BBTreeSet::insert`).
//! - Refuses read, JSON or compile failures with an error (mechanism:
//!   `anyhow::Result`/`?`); an unreadable extension root contributes no
//!   extensions.
//!
//! ## Limits
//!
//! - Built-in extensions whose directory is in
//!   `Artifact::Server::Candidate::Excluded()`, the shared deny list, or the
//!   shared test-only list (unless the `Test` switch is enabled, matching
//!   Mountain's runtime scanner) are skipped in the manifest.
//! - A built-in extension's recorded path is `<Extension>/<dir>` relative to
//!   the app root, not the staging path.
//! - An extension directory without a readable or parseable `package.json`, or
//!   without an `id`/`name`, is skipped by `Scan` without a diagnostic.

/// Derive and write the extension manifest for the tree this build produced.
///
/// # Errors
///
/// Returns an error when the manifest cannot be serialised or written.
pub fn Fn(Paths: &Layout::RestLayoutRow) -> Result<()> {
	let mut Roots: Vec<std::path::PathBuf> =
		vec![Path::new(Paths.Target).join(Paths.Extension)];

	// User roots follow the built-in root: a built-in id wins over a
	// user-installed one of the same id.
	// `HOME` is the POSIX spelling; native Windows shells set `USERPROFILE`
	// instead, so both roots are read before the user roots are skipped.
	match Hosted::Environment::Read::OS("HOME")
		.or_else(|| Hosted::Environment::Read::OS("USERPROFILE"))
	{
		Some(Home) => {
			for Each in [".land", ".fiddee", ".vscode"] {
				Roots.push(Path::new(&Home).join(Each).join(Paths.Extension));
			}
		},

		None => {},
	}

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	let mut All: Vec<Found> = Vec::new();

	let Excluded = crate::Artifact::Server::Candidate::Excluded::Fn();

	let IncludeTestExtensions =
		Common::Probe::ExtensionScan::Policy::IsEnabled::Fn(
			Common::Probe::ExtensionScan::Environment::TestEnvKey::Const,
		);

	for (Index, Root) in Roots.iter().enumerate() {
		let Builtin = Index == 0;

		for Found { ID, Path, Normalized, .. } in Scan::Fn(Root) {
			// An excluded built-in is not shipped, so it is not described
			// either - even when an additive build left its directory behind.
			if Builtin {
				let Directory = Path::new(&Path)
					.file_name()
					.and_then(|Each| Each.to_str())
					.unwrap_or("");

				if Excluded.iter().any(|Each| Each == Directory) {
					continue;
				}

				// The runtime scanner skips the same test-only extensions
				// (`vscode-test-resolver`, the API/colorize harnesses) and
				// denied directories unless the `Test` switch admits them;
				// the build-time manifest must record the same built-in
				// inventory for the same switch state.
				if !Hosted::ExtensionManifest::Inventory::IsIncludedBuiltin::Fn(
					Directory,

					&Excluded,

					Common::Probe::ExtensionScan::Deny::DenyList::Const,

					Common::Probe::ExtensionScan::Deny::TestOnlyExtensions::Const,

					IncludeTestExtensions,
				) {
					continue;
				}
			}

			match Seen.insert(ID.clone()) {
				true => {
					All.push(Found { Builtin, ID, Normalized, Path });
				},

				false => {},
			}
		}
	}

	// The manifest is a generated file: directory order differs between
	// filesystems, so the rows are sorted by id to make the bytes a function
	// of the tree.
	All.sort_by(|A, B| A.ID.cmp(&B.ID));

	let Extensions: Vec<Value> = All
		.iter()
		.map(|Each| {
			// A built-in's location is recorded relative to the app root the
			// product serves (`<root>/extensions/<dir>`), never as the
			// staging path this run happened to write. The loader resolves it
			// against the real extensions root at run time, so the manifest is
			// valid in a `.app` bundle and in a dev tree alike.
			let Recorded = match Each.Builtin {
				true => {
					Path::new(&Each.Path)
						.file_name()
						.and_then(|Name| Name.to_str())
						.map(|Name| format!("{}/{}", Paths.Extension, Name))
						.unwrap_or_else(|| Each.Path.clone())
				},

				false => Each.Path.clone(),
			};

			json!({
				"builtin": Each.Builtin,
				"id": Each.ID,
				"normalized": Each.Normalized,
				"path": Recorded,
			})
		})
		.collect();

	let Blob = json!({
		"count": Extensions.len(),
		"extensions": Extensions,
		"version": 1,
	});

	let Destination = Path::new(Paths.Target).join("extensions.manifest.json");

	Write!(&Destination, serde_json::to_string(&Blob)?);

	println!(
		"extensions\t{} manifest(s) -> {}",
		All.len(),
		Destination.display()
	);

	Ok(())
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use anyhow::Result;
use serde_json::{Value, json};

use crate::Layout;
use super::{Found::ManifestFound as Found, Scan};
