//! # Test::Compile::NLS::NLSLocalize2ReplacementKeepsValueAndOriginal: `localize2` keeps the `{ value, original }` shape and the original message even when the bundle carries a different translation

/// `localize2` keeps the `{ value, original }` shape and the original message
/// even when the bundle carries a different translation.
#[test]
pub fn Fn() {
	let Source = "const A = nls.localize2('key.a', 'Original A');\n";

	let Entries = NLS::Extract::Read::Fn::Fn(Source);

	assert_eq!(Entries.get("key.a").map(String::as_str), Some("Original A"));

	let Replaced = NLS::Replace::Rewrite::Fn::Fn(Source, &Entries);

	assert!(
		Replaced.contains("{ value: 'Original A', original: 'Original A' }"),
		"{Replaced}"
	);

	let mut Translated = NLS::Extract::Read::Fn::Fn(Source);

	Translated.insert("key.a".to_string(), "Translated A".to_string());

	let Replaced = NLS::Replace::Rewrite::Fn::Fn(Source, &Translated);

	assert!(
		Replaced.contains("{ value: 'Translated A', original: 'Original A' }"),
		"{Replaced}"
	);

	let Plain = "const B = localize('key.b', 'B');\n";

	let PlainEntries = NLS::Extract::Read::Fn::Fn(Plain);

	assert!(
		NLS::Replace::Rewrite::Fn::Fn(Plain, &PlainEntries).contains("'B'")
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
