//! # Extension::Catalog::Shared: shared runtime packages the editor aliases
//!
//! ## Contract
//!
//! - `Fn(&Layout::RestLayoutRow) -> Vec<(String, String)>`: reads the pinned
//!   `package.json` `npm:` aliases as `(package, placed name)`, keeping only
//!   the leaf of an alias chain, sorted (mechanism:
//!   `Modules::Manifest::Read_At`, `Modules::Alias::Target_Name` and
//!   `Modules::Alias::Leaves`).
//!
//! ## Limits
//!
//! - It yields no aliases when the pinned `package.json` is missing or
//!   unparseable.

/// Shared runtime packages the pinned editor aliases, as `(package, placed
/// name)`.
///
/// A manifest entry such as `"typescript":
/// "npm:@typescript/typescript6@^6.0.2"` names a package to install under
/// another directory name; the extension resolves the placed name, so the
/// placement has to honour the alias instead of a hardcoded pair.
pub fn Fn(Paths:&Layout::RestLayoutRow) -> Vec<(String, String)> {

	let Some(Parsed) =
		crate::Modules::Manifest::Read_At(Path::new(Paths.Dependency))

	else {
		return Vec::new();
	};

	let mut Aliases:Vec<(String, String)> = Vec::new();

	for Section in ["dependencies", "devDependencies"] {
		let Some(Map) = crate::Modules::Manifest::Object(&Parsed, Section)

		else {
			continue;
		};

		for (Name, Value) in Map {
			let Some(Spec) = Value.as_str() else {
				continue;
			};

			let Some(Package) = crate::Modules::Alias::Target_Name(Spec) else {
				continue;
			};

			if !Aliases.iter().any(|(Each, _)| Each == &Package) {
				Aliases.push((Package, Name.clone()));
			}
		}
	}

	// A build-tool alias chain (`@typescript/native -> typescript`, `typescript
	// -> @typescript/typescript6`) resolves only its leaf: the placed name an
	// extension resolves at run time is the one no other alias installs over.
	crate::Modules::Alias::Leaves(&Aliases)
}

use std::path::Path;

use crate::Layout;
