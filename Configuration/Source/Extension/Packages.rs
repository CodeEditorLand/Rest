//! # Extension::Packages: place the runtime packages the built-ins import
//!
//! ## Contract
//!
//! - `Fn(&Layout::Struct) -> anyhow::Result<()>`: resolves the dependency
//!   closure of the shipped built-ins from the store's `Extension` rows (or the
//!   live `Extension::Catalog::Fn` derivation when the store is absent or
//!   empty) and places it into `<Target>/<Extension>/node_modules`, adding the
//!   pinned alias packages.
//! - `MUST` exclude packages of excluded built-ins: `Dependency_Names` filters
//!   rows whose directory is in `Artifact::Server::Candidate::Excluded()`
//!   (mechanism: `Excluded` list).
//! - `MUST` honour pinned alias chains: a placed alias distribution wins over
//!   its alias target, otherwise the target is placed under the alias name
//!   (mechanism: `Modules::Resolves::Fn`).
//! - Refuses an unreadable store or a package that cannot be placed with an
//!   error (mechanism: `anyhow::Result`/`Modules::Place::Fn`).
//!
//! ## Limits
//!
//! - A missing store file falls back to a live catalogue derivation; a store
//!   file that exists but cannot be read is an error.
//! - Package contents and versions are not verified here; placement delegates
//!   to `Modules::Place::Fn`.
//!
//! Because: compiled node extensions keep bare imports, and the names come from
//! the derived rows so the package manifest gate and this placement cannot
//! disagree.

/// Place every runtime package the shipped built-ins depend on.
///
/// # Errors
///
/// Returns an error when the store cannot be read or `Modules::Place::Fn`
/// cannot place a dependency.
pub fn Fn(Paths:&Layout::Struct) -> anyhow::Result<()> {

	// The store path is the build's declared one
	// (`CLI::Run::Service::Store::Path`); a failed read is an error, never an
	// empty row list. Only an absent store file falls back to the live
	// derivation below.
	let StorePath = crate::CLI::Run::Service::Store::Path();

	let mut Rows = if Path::new(&StorePath).is_file() {
		Store::Interface::Extension::Read(Path::new(&StorePath))
			.map_err(|Why| anyhow::anyhow!("extension rows: {Why}"))?
	} else {
		Vec::new()
	};

	if Rows.is_empty() {
		Rows = crate::Extension::Catalog::Fn::Fn(
			&crate::Layout::Default::Fn::Fn(),
		)
		.Rows;
	}

	let Excluded = crate::Artifact::Server::Candidate::Excluded::Fn();

	let mut Names =
		crate::Extension::Catalog::Dependency_Names::Fn(&Rows, &Excluded);

	// Packages the pinned editor aliases to another directory name (the
	// shared tsserver among them): the extension resolves the placed name.
	// When a distribution is installed under that placed name, it wins over
	// the alias target - the alias may be a build-time typecheck package
	// without the runtime server file the extension looks for.
	let mut Shared:Vec<(String, String)> = Vec::new();

	for (Package, Alias) in
		crate::Extension::Catalog::Shared::Fn(&crate::Layout::Default::Fn::Fn())

	{
		match crate::Modules::Resolves::Fn(&Alias) {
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

	crate::Modules::Place::Fn(&Names, &Destination, &Shared)
}

use std::path::Path;

use crate::Layout;
