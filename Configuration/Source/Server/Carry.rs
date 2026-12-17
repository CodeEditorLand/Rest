//! # Server::Carry: the asset half of the compile
//!
//! ## What this is
//!
//! Copies every non-code file from the source tree into the output tree.
//!
//! ## Why it exists
//!
//! The compile writes `.ts` and nothing else, so without this the tree ships no
//! stylesheets, no `codicon.ttf`, no images and no `.html` - the workbench
//! loads and shows no icons, because the font its CSS points at does not exist.
//! This is the asset half of the build, and it belongs to the same mutation as
//! the compile that produces the half it complements.
//!
//! ## What it refuses
//!
//! - A second exclusion list: the compile's own exclusions are passed in, so
//!   the halves describe one set of inputs - a test fixture is not shipped just
//!   because it is a `.png`.
//! - Code carried as an asset: `.tsx` and `.mts` are TypeScript the compiler
//!   does not compile yet; carrying them would put source in a tree whose whole
//!   point is that it is the compiled half.

/// Copy every non-code file from the source tree into the output tree.
pub fn Fn(From:&str, To:&str, Exclusions:&[&str]) -> anyhow::Result<usize> {
	let mut Carried = 0usize;

	for Each in walkdir::WalkDir::new(From) {
		let Entry = match Each {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		let Relative = match Entry.path().strip_prefix(From) {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		let Text = Relative.to_string_lossy();

		if Exclusions.iter().any(|Each| !Each.is_empty() && Text.contains(Each))
			|| crate::Classify::SourceType::Fn(&Text).is_typescript()
		{
			continue;
		}

		let Target = std::path::Path::new(To).join(Relative);

		match Target.parent() {
			Some(Parent) => {
				std::fs::create_dir_all(Parent)?;
			},

			None => {},
		}

		std::fs::copy(Entry.path(), &Target)?;

		Carried += 1;
	}

	Ok(Carried)
}
