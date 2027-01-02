//! # Test::Extension::EveryMainEntryHasASourceRoot: every shipped extension that declares a node entry has a source root

/// Every shipped extension that declares a node entry has a source root.
#[test]
pub fn Fn() {
	let Paths = Layout::Default::Fn::Fn();

	let Outcome = Catalog::Fn::Fn(&Paths);

	assert!(
		Outcome.Rows.len() > 50,
		"the pinned tree holds the built-in extensions, got {}",
		Outcome.Rows.len()
	);

	let Excluded = Excluded();

	let Root = Path::new(Paths.Dependency).join(Paths.Extension);

	let mut Checked = 0usize;

	let mut Missing: Vec<String> = Vec::new();

	for Row in &Outcome.Rows {
		if Excluded.iter().any(|Each| Each == &Row.Directory) {
			continue;
		}

		let Some(Entry) = &Row.Main else {
			continue;
		};

		let Directory = Root.join(&Row.Directory);

		let Some((Source, _)) =
			LibraryRest::Extension::Manifest::Roots::Fn(&Directory, Entry)
		else {
			// A `dist/` bundle is not a per-file compile.
			continue;
		};

		Checked += 1;

		if !Source.is_dir() {
			Missing.push(format!("{} ({})", Row.Directory, Entry));
		}
	}

	assert!(Checked > 0, "at least one extension declares an out/ entry");

	assert!(
		Missing.is_empty(),
		"extensions declare an out/ main with no src root: {:?}",
		Missing
	);
}

use std::path::{Path, PathBuf};

use LibraryRest::{
	Artifact::Server::Candidate::Excluded::Fn as Excluded,
	Extension::Catalog,
	Layout,
};
