//! # Extension::Packages: place the runtime packages the built-ins import
//!
//! ## Contract
//!
//! - `Fn(&Layout::Struct) -> anyhow::Result<()>`: resolves the dependency
//!   closure of the shipped built-ins from the store's `Extension` rows (or the
//!   live `Extension::Catalog::Fn` derivation when the store is absent or
//!   empty) and places it under `<Target>/<Extension>`: the hoisted packages in
//!   `<Target>/<Extension>/node_modules`, a compatible conflicting version in
//!   the requiring package's or extension's own `node_modules`, adding the
//!   pinned alias packages. Packages that load the extension API (`vscode`)
//!   from runtime JavaScript, and packages that transitively depend on one, are
//!   always placed inside each consuming extension's own `node_modules` so the
//!   extension host attributes their API calls to that extension.
//! - `MUST` exclude packages of excluded built-ins: `Dependency_Names` filters
//!   rows whose directory is in `Artifact::Server::Candidate::Excluded()`
//!   (mechanism: `Excluded` list).
//! - `MUST` carry each row's declared `name@range` dependency (and the row's
//!   directory as its scope) into `Modules::Place::Scoped`, so a version is
//!   chosen against the requiring extension's range instead of hoisting one
//!   version per name regardless of compatibility (mechanism:
//!   `Modules::Place::Requirement`).
//! - `MUST` honour pinned alias chains: an installed alias target is placed
//!   under the alias name; a distribution installed under the alias name is
//!   used only when the target itself is not installed (mechanism:
//!   `Modules::Resolves::Fn`).
//! - `MUST` place the real distribution when an installed alias target is a
//!   pure re-export facade (`@typescript/typescript6` forwarding to its
//!   npm-aliased `@typescript/old`, the classic `typescript@6` compiler): the
//!   alias name receives the real package files, and a TypeScript compiler
//!   distribution keeps its runtime `lib/*.d.ts` files during placement, so
//!   language servers find `node_modules/typescript/lib/lib.*.d.ts` and
//!   `lib/tsserver.js` (mechanism: `Modules::Place::Plan` and
//!   `Modules::Exclusions::Fn`).
//! - `MUST` add the runtime-only edges declared under Rest's own manifest
//!   `landRuntimeDependencies` as shared (unscoped) requirements, so a package
//!   a placed manifest requires without declaring it is still hoisted beside
//!   the extensions that load it (mechanism: `Runtime_Dependencies`).
//! - Refuses an unreadable store or a package that cannot be placed with an
//!   error (mechanism: `anyhow::Result`/`Modules::Place::Fn`).
//! - With `LAND_REACTOR_BUILD=1`, the placed package file tree is
//!   content-addressed through `Incremental` and the Rest build cache: an
//!   unchanged installed closure, requirements, aliases, exclusions and
//!   generator with verified placed files skips resolution and copying; a
//!   missing or altered placed file is restored atomically from the cached tree
//!   object or placed again. Without the gate the existing placement runs
//!   unchanged.
//!
//! ## Limits
//!
//! - A missing store file falls back to a live catalogue derivation; a store
//!   file that exists but cannot be read is an error.
//! - Package contents and versions are not verified here; placement delegates
//!   to `Modules::Place::Fn`.
//! - Engine and peer warnings printed by `Modules::Place::Fn` are not
//!   re-emitted on a content-addressed cache hit; the closure and placed files
//!   are unchanged by those warnings.
//! - The cache only skips the deterministic placement copy: the closure is
//!   still resolved and every source and placed file is hashed to prove input
//!   and output identity. Empty directories are not tracked, and a closure with
//!   a missing required dependency, a duplicate alias or an unkeyable source
//!   path stays on the uncached path.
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

	let mut Requirements:Vec<crate::Modules::Place::Requirement> = Vec::new();

	for Row in &Rows {
		if Excluded.iter().any(|Each| Each == &Row.Directory) {
			continue;
		}

		let Scope = match Row.Directory.is_empty() {
			true => None,

			false => Some(Row.Directory.clone()),
		};

		for Dependency in &Row.Dependencies {
			let (Name, Range) = match Dependency.rsplit_once('@') {
				Some((Name, Range)) if !Name.is_empty() => {
					(Name.to_string(), Range.to_string())
				},

				_ => (Dependency.clone(), String::from("*")),
			};

			if !Requirements.iter().any(|Each| {
				Each.Name == Name && Each.Range == Range && Each.Scope == Scope
			}) {
				Requirements.push(crate::Modules::Place::Requirement {
					Name,

					Range,

					Scope:Scope.clone(),
				});
			}
		}
	}

	// Runtime-only packages the placed manifests omit: their code requires
	// them directly, but no published `dependencies` entry brings them into
	// the closure. Rest's own manifest declares those edges under
	// `landRuntimeDependencies`; they become shared (unscoped) requirements so
	// the package is hoisted beside the extensions that load it.
	for (Name, Range) in Runtime_Dependencies() {
		if !Requirements.iter().any(|Each| {
			Each.Name == Name && Each.Range == Range && Each.Scope.is_none()
		}) {
			Requirements.push(crate::Modules::Place::Requirement {
				Name,

				Range,

				Scope:None,
			});
		}
	}

	// Packages the pinned editor aliases to another directory name (the
	// shared tsserver among them): the extension resolves the placed name.
	// Prefer the installed alias target, placed under the alias name. The
	// workspace may also install an unrelated distribution under that name
	// for Land's own tooling (for example `typescript@7`, the native compiler
	// without the classic compiler API), so a distribution under the placed
	// name wins only when the pinned target is not installed.
	let mut Shared:Vec<(String, String)> = Vec::new();

	for (Package, Alias) in
		crate::Extension::Catalog::Shared::Fn(&crate::Layout::Default::Fn::Fn())
	{
		let Target_Installed = crate::Modules::Resolves::Fn(&Package);

		let Alias_Installed = crate::Modules::Resolves::Fn(&Alias);

		match Target_Installed || !Alias_Installed {
			false => {
				if !Requirements
					.iter()
					.any(|Each| Each.Name == Alias && Each.Scope.is_none())
				{
					Requirements.push(crate::Modules::Place::Requirement {
						Name:Alias,

						Range:String::from("*"),

						Scope:None,
					});
				}
			},

			true => {
				if !Requirements
					.iter()
					.any(|Each| Each.Name == Package && Each.Scope.is_none())
				{
					Requirements.push(crate::Modules::Place::Requirement {
						Name:Package.clone(),

						Range:String::from("*"),

						Scope:None,
					});
				}

				Shared.push((Package, Alias));
			},
		}
	}

	Requirements.sort_by(|A, B| {
		(&A.Name, &A.Range, &A.Scope).cmp(&(&B.Name, &B.Range, &B.Scope))
	});

	let Root = Path::new(Paths.Target).join(Paths.Extension);

	let Context = Rest_Cache::Context::For_Target(Path::new(Paths.Target));

	Place(&Requirements, &Root, &Shared, Context.as_ref())
}

/// Place one runtime package closure through the content-addressed cache when
/// `Context` is present (the reactor build gate is on), otherwise through the
/// range-aware placement path. `Root` is the extensions directory that
/// contains `node_modules` and each scoped extension directory.
pub(crate) fn Place(
	Requirements:&[crate::Modules::Place::Requirement],

	Root:&Path,

	Aliases:&[(String, String)],

	Context:Option<&Rest_Cache::Context>,
) -> anyhow::Result<()> {
	match Context {
		Some(Context) => {
			Incremental::Place(Requirements, Root, Aliases, Context)
		},

		None => crate::Modules::Place::Scoped(Requirements, Root, Aliases),
	}
}

/// Runtime-only package edges declared in Rest's own manifest under
/// `landRuntimeDependencies` as `name -> range`.
///
/// Reads the manifest from the run's working directory first (the Rest crate
/// root for a build), then from the compile-time crate root. An absent or
/// unparseable manifest contributes no edges.
fn Runtime_Dependencies() -> Vec<(String, String)> {
	for Candidate in
		["package.json", concat!(env!("CARGO_MANIFEST_DIR"), "/package.json")]
	{
		let Ok(Raw) = std::fs::read_to_string(Candidate) else {
			continue;
		};

		let Ok(Parsed) = serde_json::from_str::<serde_json::Value>(&Raw) else {
			continue;
		};

		let Some(Map) = Parsed
			.get("landRuntimeDependencies")
			.and_then(|Each| Each.as_object())
		else {
			continue;
		};

		let mut Out:Vec<(String, String)> = Map
			.iter()
			.filter_map(|(Name, Range)| {
				Range.as_str().map(|Range| (Name.clone(), Range.to_string()))
			})
			.collect();

		if !Out.is_empty() {
			Out.sort();

			return Out;
		}
	}

	Vec::new()
}

/// Content-addressed reuse for the placed runtime package tree.
mod Incremental;

#[cfg(test)]
mod Tests;

use std::path::Path;

use crate::{Compiler::BuildCache::Cache as Rest_Cache, Layout};
