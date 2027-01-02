//! # Test::Extension::RestoredUpstreamOriginalsStayShipped: restored upstream built-ins stay outside the `BuiltIn` exclusion family and keep a source root for every declared per-file `out/` entry, so

/// Restored upstream built-ins stay outside the `BuiltIn` exclusion family and
/// keep a source root for every declared per-file `out/` entry, so the thin
/// Rest compile stage builds the upstream TypeScript originals.
#[test]
pub fn Fn() {
	let Families = LibraryRest::Exclude::Family::Fn();

	let BuiltIn = Families
		.iter()
		.find(|Each| Each.Identity == "BuiltIn")
		.expect("BuiltIn family");

	// Upstream originals restored with thin Rest shims: the notebook, preview
	// and merge built-ins, the test resolver, the GitHub authentication
	// provider and GitHub integration extension, the dependency-free task
	// detectors and the PHP and npm language/task extensions.
	let Restored = [
		"ipynb",
		"markdown-math",
		"simple-browser",
		"merge-conflict",
		"search-result",
		"vscode-test-resolver",
		"github-authentication",
		"github",
		"grunt",
		"jake",
		"php-language-features",
		"npm",
	];

	let Paths = LibraryRest::Layout::Default::Fn::Fn();

	let Outcome = LibraryRest::Extension::Catalog::Fn::Fn(&Paths);

	let Root = std::path::Path::new(Paths.Dependency).join(Paths.Extension);

	let mut Checked = 0usize;

	for Name in Restored {
		let Pattern = format!("/extensions/{Name}");

		assert!(
			!BuiltIn.Patterns.contains(&Pattern.as_str()),
			"{Name} must not be in the BuiltIn exclusion family"
		);

		let Directory = Root.join(Name);

		assert!(
			Directory.is_dir(),
			"{Name} must exist in the pinned upstream extensions tree"
		);

		let Row = Outcome
			.Rows
			.iter()
			.find(|Each| Each.Directory == Name)
			.unwrap_or_else(|| {
				panic!("{Name} missing from the derived catalog")
			});

		// Every declared per-file `out/` entry compiles from its `src/` root.
		for Entry in
			[Row.Main.as_deref(), Row.Browser.as_deref()].into_iter().flatten()
		{
			if let Some((Source, _)) =
				LibraryRest::Extension::Manifest::Roots::Fn(&Directory, Entry)
			{
				Checked += 1;

				assert!(
					Source.is_dir(),
					"{Name} declares {Entry} but has no source root {}",
					Source.display()
				);
			}
		}
	}

	assert!(
		Checked >= Restored.len(),
		"every restored extension with an out/ entry must have a source root, \
		 checked {Checked}"
	);
}
