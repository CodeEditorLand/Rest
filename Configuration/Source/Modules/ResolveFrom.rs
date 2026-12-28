//! # Modules::ResolveFrom: resolve a dependency from a requiring package

/// Resolves `<Name>` the way Node resolves a bare specifier from `Parent`:
/// walk up from the requiring package's real directory, checking each
/// ancestor's `node_modules/<Name>` and, when the ancestor is itself a
/// `node_modules` directory (pnpm's virtual store), its sibling `<Name>`.
pub fn Fn(Parent:&Path, Name:&str) -> Option<PathBuf> {

	let mut Cursor = Some(Parent);

	while let Some(Directory) = Cursor {
		let Candidate = Directory.join("node_modules").join(Name);

		if Candidate.join("package.json").is_file() {
			return Some(Candidate);
		}

		if Directory.file_name().and_then(|Each| Each.to_str())

			== Some("node_modules")

		{
			let Sibling = Directory.join(Name);

			if Sibling.join("package.json").is_file() {
				return Some(Sibling);
			}
		}

		Cursor = Directory.parent();
	}

	None
}

use std::path::{Path, PathBuf};
