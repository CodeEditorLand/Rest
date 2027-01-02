//! # Test::Compile::NLS::NLSReplacesObjectKeysAndFormatsTrailingArguments: object-key localization calls are replaced, literal trailing arguments format `{n}` at build time, and dynamic ones keep the inline run-time formatter

/// Object-key localization calls are replaced, literal trailing arguments
/// format `{n}` placeholders at build time, and dynamic trailing arguments
/// keep the inline run-time formatter.
#[test]
pub fn Fn() {
	let Object = "const A = nls.localize({ key: 'obj.key', comment: ['note'] }, \
	              'Object Default');\n";

	let ObjectEntries = NLS::Extract::Read::Fn::Fn(Object);

	let Replaced = NLS::Replace::Rewrite::Fn::Fn(Object, &ObjectEntries);

	assert!(Replaced.contains("'Object Default'"), "{Replaced}");

	assert!(!Replaced.contains("nls.localize"), "{Replaced}");

	let Literal = "const A = localize('k', 'Hello {0}', 'World');\n";

	let LiteralEntries = NLS::Extract::Read::Fn::Fn(Literal);

	assert_eq!(LiteralEntries.get("k").map(String::as_str), Some("Hello {0}"));

	let Formatted = NLS::Replace::Rewrite::Fn::Fn(Literal, &LiteralEntries);

	assert!(Formatted.contains("'Hello World'"), "{Formatted}");

	let Dynamic = "const A = localize('k', 'Hello {0}', Name);\n";

	let DynamicEntries = NLS::Extract::Read::Fn::Fn(Dynamic);

	let Inline = NLS::Replace::Rewrite::Fn::Fn(Dynamic, &DynamicEntries);

	assert!(Inline.contains("a.length===0?m"), "{Inline}");

	assert!(Inline.contains("('Hello {0}',[Name])"), "{Inline}");

	let Two = "const A = localize2('k', 'Hello {0}', 'World');\n";

	let TwoEntries = NLS::Extract::Read::Fn::Fn(Two);

	let mut Translated = NLS::Extract::Read::Fn::Fn(Two);

	Translated.insert("k".to_string(), "Hi {0}".to_string());

	assert_eq!(TwoEntries.get("k").map(String::as_str), Some("Hello {0}"));

	let TwoReplaced = NLS::Replace::Rewrite::Fn::Fn(Two, &Translated);

	assert!(
		TwoReplaced.contains("{ value: 'Hi World', original: 'Hello World' }"),
		"{TwoReplaced}"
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
