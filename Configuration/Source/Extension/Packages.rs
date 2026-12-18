//! # Extension::Packages: place the runtime packages the built-ins import
//!
//! ## What this is
//!
//! Resolves the dependency closure of the shipped built-in extensions from the
//! store's derived `Extension` rows (or the same derivation when the store file
//! is absent) and places it into `<Target>/extensions/node_modules`, the
//! directory a node extension resolves bare imports against.
//!
//! ## Why it exists
//!
//! A built-in node extension is compiled per file: its relative imports become
//! sibling modules and its bare imports stay as written. Upstream ships the
//! packages they name in `extensions/node_modules`; without that directory the
//! extension throws `ERR_MODULE_NOT_FOUND` the moment it activates. The names
//! are not listed here: they come from the derived rows, so the package
//! manifest gate and this placement cannot disagree.
//!
//! ## What it refuses
//!
//! - A dependency that resolves to no installed package: reported by name by
//!   `Modules::Place`, never silently dropped.

use std::path::Path;

use crate::Layout;

/// Place every runtime package the shipped built-ins depend on.
pub fn Fn(Paths:&Layout::Struct) -> anyhow::Result<()> {
	// The store path is the build's declared one
	// (`CLI::Dispatch::Store::Path`); a failed read is an error, never an empty
	// row list. Only an absent store file falls back to the live derivation
	// below.
	let StorePath = crate::CLI::Dispatch::Store::Path();

	let mut Rows = if Path::new(&StorePath).is_file() {
		Store::Extension::Read(Path::new(&StorePath))
			.map_err(|Why| anyhow::anyhow!("extension rows: {Why}"))?
	} else {
		Vec::new()
	};

	if Rows.is_empty() {
		Rows =
			crate::Extension::Catalog::Fn(&crate::Layout::Default::Fn()).Rows;
	}

	let Excluded = crate::Artifact::Server::Candidate::Excluded();

	let mut Names =
		crate::Extension::Catalog::Dependency_Names(&Rows, &Excluded);

	// Packages the pinned editor aliases to another directory name (the
	// shared tsserver among them): the extension resolves the placed name.
	// When a distribution is installed under that placed name, it wins over
	// the alias target - the alias may be a build-time typecheck package
	// without the runtime server file the extension looks for.
	let mut Shared:Vec<(String, String)> = Vec::new();

	for (Package, Alias) in
		crate::Extension::Catalog::Shared(&crate::Layout::Default::Fn())
	{
		match crate::Modules::Resolves(&Alias) {
			true => {
				if !Names.iter().any(|Each| Each == &Alias) {
					Names.push(Alias);
				}
			},

			false => {
				if !Names.iter().any(|Each| Each == &Package) {
					Names.push(Package.clone());
				}

				Shared.push((Package, Alias));
			},
		}
	}

	Names.sort();

	let Destination =
		Path::new(Paths.Target).join(Paths.Extension).join("node_modules");

	crate::Modules::Place(&Names, &Destination, &Shared)
}
