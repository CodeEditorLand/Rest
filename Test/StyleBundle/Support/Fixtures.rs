//! # Test::StyleBundle::Support::Fixtures: write the fixtures and return the entry path and the fixture root

/// Write the fixtures and return the entry path and the fixture root.
pub fn Fn() -> (PathBuf, PathBuf) {
	let Root = Scratch::Dir::Fn("rest-style-bundle", "fixture");

	std::fs::write(Root.join("shared.css"), ".Shared { color: green; }\n")
		.expect("shared fixture is written");

	std::fs::write(
		Root.join("part.css"),
		"@import \"./shared.css\";\n.Part { color: blue; }\n",
	)
	.expect("part fixture is written");

	let Entry = Root.join("entry.css");

	std::fs::write(
		&Entry,
		"@import \"./shared.css\";\n@import \"./part.css\";\n.Entry { color: \
		 red; }\n",
	)
	.expect("entry fixture is written");

	(Entry, Root)
}

use std::path::PathBuf;

use lightningcss::targets::Targets;
use LibraryRest::Style::Bundle;
use TestSupport::Scratch;
