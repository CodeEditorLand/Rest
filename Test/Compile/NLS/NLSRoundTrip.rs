//! # Test::Compile::NLS::NLSRoundTrip: NLS extraction, replacement, bundle generation and metadata round-trip one localized string

/// NLS extraction, replacement, bundle generation and metadata round-trip one
/// localized string.
#[test]
pub fn Fn() {
	let Source = "const A = nls.localize('hello', 'Hello World');\n";

	let Entries = NLS::Extract::Read::Fn::Fn(Source);

	assert_eq!(Entries.get("hello").map(String::as_str), Some("Hello World"));

	assert!(
		NLS::Replace::Rewrite::Fn::Fn(Source, &Entries)
			.contains("'Hello World'")
	);

	let Bundle = NLS::Generate::Fn(&Entries, "en");

	assert_eq!(Bundle.Language, "en");

	assert_eq!(Bundle.Entries.len(), 1);

	assert!(!Bundle.Hash.is_empty());

	assert_eq!(NLS::Metadata::Fn::Fn(&Bundle)["hello"]["value"], "Hello World");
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
