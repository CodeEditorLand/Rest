//! # Test::Compile::NLS::NLSMessagesAndTreeKeepSourceOrder: `NLS::Extract::Read::Messages` keeps every default in source order and `NLS::Extract::Read::Tree` walks a compiled tree, skipping generated message files and declarations

/// `NLS::Extract::Read::Messages` keeps every default in source order (repeats
/// included) and `NLS::Extract::Read::Tree` walks a compiled tree while
/// skipping generated message files and declaration files.
#[test]
pub fn Fn() {
	assert_eq!(
		NLS::Extract::Read::Messages::Fn(
			"localize('a', 'First');\nlocalize2('b', 'Second');\nlocalize('a', \
		 'Again');\n"
		),
		vec!["First", "Second", "Again"]
	);

	let Directory = tempfile::tempdir().expect("temp dir");

	std::fs::write(
		Directory.path().join("a.js"),
		"localize('a', 'A'); localize('b', 'B');\n",
	)
	.expect("write a.js");

	std::fs::write(Directory.path().join("b.ts"), "localize2('c', 'C');\n")
		.expect("write b.ts");

	std::fs::write(
		Directory.path().join("nls.messages.js"),
		"localize('x', 'Skip');\n",
	)
	.expect("write generated message file");

	std::fs::write(
		Directory.path().join("d.d.ts"),
		"declare const X: string;\n",
	)
	.expect("write declaration");

	assert_eq!(
		NLS::Extract::Read::Tree::Fn(Directory.path()),
		vec!["A", "B", "C"]
	);
}

use LibraryRest::{
	Build,
	Bundle,
	Compiler,
	Configuration,
	Mangle,
	NLS,
	Worker,
};
