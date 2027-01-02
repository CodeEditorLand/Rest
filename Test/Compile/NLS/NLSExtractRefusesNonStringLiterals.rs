//! # Test::Compile::NLS::NLSExtractRefusesNonStringLiterals: NLS extraction ignores calls whose key or value is not a string literal, unrelated receivers, and keeps the first default for duplicate keys

/// NLS extraction ignores calls whose key or value is not a string literal,
/// unrelated receivers, and keeps the first default for duplicate keys.
#[test]
pub fn Fn() {
	let Entries = NLS::Extract::Read::Fn::Fn(
		r#"
const A = localize('key.a', 'Default A');
const B = localize(KEY_CONSTANT, 'Ignored key');
const C = localize('key.c', someValue);
const D = localize('key.d', `template`);
const E = localize('key.e', 42);
const F = other.localize('key.f', 'Ignored receiver');
const G = nls.localize('key.a', 'Second default');
const H = nls.localize2('key.h', 'Default H');
"#,
	);

	assert_eq!(Entries.len(), 2);

	assert_eq!(Entries.get("key.a").map(String::as_str), Some("Default A"));

	assert_eq!(Entries.get("key.h").map(String::as_str), Some("Default H"));

	assert!(!Entries.contains_key("key.c"));

	assert!(!Entries.contains_key("key.d"));

	assert!(!Entries.contains_key("key.e"));

	assert!(!Entries.contains_key("key.f"));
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
