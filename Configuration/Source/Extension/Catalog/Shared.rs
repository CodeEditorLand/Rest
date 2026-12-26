//! # Extension::Catalog::Shared: shared runtime packages the editor aliases
//!
//! ## Contract
//!
//! - `Fn(&Layout::Struct) -> Vec<(String, String)>`: reads the pinned
//!   `package.json` `npm:` aliases as `(package, placed name)`, keeping only
//!   the leaf of an alias chain, sorted.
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
pub fn Fn(Paths:&Layout::Struct) -> Vec<(String, String)> {

	let Manifest = Path::new(Paths.Dependency).join("package.json");

	let Raw = R!(Take_Ok_Or(
		std::fs::read_to_string(&Manifest),

		Each,

		_,

		return Vec::new()
	));

	let Parsed:Value =
		R!(Take_Ok_Or(serde_json::from_str(&Raw), Each, _, return Vec::new()));

	let mut Aliases:Vec<(String, String)> = Vec::new();

	for Section in ["dependencies", "devDependencies"] {
		let Map = R!(Let_Some(
			Parsed.get(Section).and_then(|Each| Each.as_object()),

			Map,

			{
				continue;
			}
		));

		for (Name, Value) in Map {
			let Alias = R!(Let_Some(
				Value.as_str().and_then(|Each| Each.strip_prefix("npm:")),

				Alias,

				{
					continue;
				}
			));

			let Package = match Alias.rsplit_once('@') {
				Some((Each, _)) if !Each.is_empty() => Each.to_string(),

				_ => Alias.to_string(),
			};

			if !Aliases.iter().any(|(Each, _)| Each == &Package) {
				Aliases.push((Package, Name.clone()));
			}
		}
	}

	// A build-tool alias chain (`@typescript/native -> typescript`, `typescript
	// -> @typescript/typescript6`) resolves only its leaf: the placed name an
	// extension resolves at run time is the one no other alias installs over.
	let mut Out:Vec<(String, String)> = Aliases
		.iter()
		.filter(|(Package, Placed)| {
			!Aliases.iter().any(|(Other, Each)| {
				Other != Package && Each == Package && Each != Placed
			})
		})
		.cloned()
		.collect();

	Out.sort();

	Out
}

use std::path::Path;

use serde_json::Value;

use crate::Layout;
