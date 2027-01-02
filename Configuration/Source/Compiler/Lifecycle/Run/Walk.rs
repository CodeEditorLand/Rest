//! # Compiler::Lifecycle::Run::Walk: the files one build processes
//!
//! ## Contract
//!
//! - `Fn(<Roots>, <Exclude>, <Pattern>) -> Vec<(String, String)>`: walks every
//!   root, keeps files whose slash-normalised path ends with `Pattern` and is
//!   not `.d.ts`, skips excluded paths, and returns `(path, root)` pairs in
//!   root order, de-duplicated globally.
//! - Refuses a declaration file: `.d.ts` paths are skipped (mechanism:
//!   `ends_with` check).
//! - Refuses an excluded path: non-empty `Exclude` fragments are substring
//!   matched against the slash-normalised lossy full path, so `/test/` and
//!   `node_modules` behave the same on Windows and POSIX hosts (mechanism:
//!   `continue` in the walk).
//! - `MUST` preserve root order and keep each file's originating root
//!   (mechanism: ordered `Hosted::Execution::Rayon::Map` and sequential merge).
//!
//! ## Limits
//!
//! - An unreadable entry is skipped; the walk does not report it.
//! - It follows symlinks and matches `Pattern` by suffix, not as a glob.

/// Collect the files the compile will process: `(path, root)` pairs in root
/// order, de-duplicated across nested roots.
pub fn Fn(
	Roots: &[String],

	Exclude: &[String],

	Pattern: &str,
) -> Vec<(String, String)> {
	// Every configured root is its own walk, so the roots are walked on the
	// shared Hosted Rayon pool through the ordered Hosted::Execution map and
	// their file lists are merged in root order. The merge keeps the global
	// de-duplication and the order a sequential walk produced.
	let PerRoot: Vec<Vec<(String, String)>> = Hosted::Execution::Rayon::Map(
		Roots,
		|Root: &String| -> Vec<(String, String)> {
			let mut Local: Vec<(String, String)> = Vec::new();

			let mut Seen: bbtree::unsync::BBTreeSet<String> =
				bbtree::unsync::BBTreeSet::new();

			for Each in WalkDir::new(Root).follow_links(true) {
				let Entry = R!(Take_Ok_Or(Each, Each, _, continue));

				let Path = Entry.path();

				let Text = Path.to_string_lossy();

				let Normalised = Spatial::Path::Slash::Fn(&Text);

				// The declared exclusions, applied where the files are
				// chosen. Substring match on the slash-normalised full path,
				// the same rule the default walk uses.
				if Exclude.iter().any(|Each| {
					!Each.is_empty() && Normalised.contains(Each.as_str())
				}) {
					continue;
				}

				if !Path.is_file()
					|| !Normalised.ends_with(Pattern)
					|| Text.ends_with(".d.ts")
				{
					continue;
				}

				// A nested root would otherwise compile the same file twice.
				if Seen.insert(Text.to_string()) {
					Local.push((Text.to_string(), Root.clone()));
				}
			}

			Local
		},
	);

	let mut Files: Vec<(String, String)> = Vec::new();

	let mut Seen: bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	for Local in PerRoot {
		for (Text, Root) in Local {
			// A nested root would otherwise compile the same file twice.
			if Seen.insert(Text.clone()) {
				Files.push((Text, Root));
			}
		}
	}

	Files
}

use walkdir::WalkDir;
