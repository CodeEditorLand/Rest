//! # Server::Dependency: the runtime packages the compiled tree references
//!
//! ## What this is
//!
//! The intersection of what the dependency's own `package.json` declares and
//! what the compiled modules mention as a specifier.
//!
//! ## Why it exists
//!
//! The set is derived, not maintained. The hand-list this replaces
//! (`DefaultPackages` in `Plugin/Copy/Copy/Node/Modules.ts`) was eleven names
//! kept in step by hand, which is why the build failed the moment one of them
//! was not installed.
//!
//! ## What it refuses
//!
//! - A text match for a package name: the specifiers come from the AST, not
//!   from a scan of the file's text - a name in a comment or a string is not a
//!   dependency.
//! - A relative or absolute path: only a bare specifier names a package.
//! - A package the dependency does not declare: not reported.

use bbtree::unsync::BBTreeMap;

use super::File;
use crate::Layout;

/// The runtime packages the compiled tree actually references.
pub fn Fn(
	Paths:&Layout::Struct,

	Out:&str,
) -> anyhow::Result<Vec<(String, String)>> {
	let Manifest = Read!(Join!(Paths.Dependency, "package.json"));

	let Parsed:serde_json::Value = serde_json::from_str(&Manifest)?;

	let Declared =
		R!(Parsed |> Key("dependencies") |> Objected).ok_or_else(|| {
			anyhow::anyhow!(
				"no `dependencies` in {}/package.json",
				Paths.Dependency
			)
		})?;

	let mut Referenced:BBTreeMap<String, String> = Default::default();

	for Entry in File::Fn(Out, "js") {
		let Text = Read!(Entry.path());

		// The specifiers come from the AST, not from matching a package name
		// against the file's text: a name that appears in a comment, a string
		// or an unrelated table is not a dependency, and a specifier reaching
		// into a subpath (`@scope/pkg/sub`) still names the package.
		for Specifier in crate::Reach::Specifiers(&Text, Entry.path()) {
			let Name = match Package(&Specifier) {
				Some(Each) => Each,

				None => continue,
			};

			match Declared.get(&Name) {
				Some(Version) => {
					Referenced.insert(
						Name,
						R!(Version.as_str() |> Map(|Each| Each.to_string()) |> Default),
					);
				},

				None => {},
			}
		}
	}

	Ok(Referenced.into_iter().collect())
}

/// The package a specifier names, or `None` for a relative or absolute path.
fn Package(Specifier:&str) -> Option<String> {
	if Specifier.starts_with('.') || Specifier.starts_with('/') {
		return None;
	}

	let Parts:Vec<&str> = Specifier.split('/').collect();

	match Parts.first() {
		Some(Each) if Each.starts_with('@') => {
			match Parts.get(1) {
				Some(Second) => Some(format!("{}/{}", Each, Second)),

				None => None,
			}
		},

		Some(Each) if !Each.is_empty() => Some(Each.to_string()),

		_ => None,
	}
}
