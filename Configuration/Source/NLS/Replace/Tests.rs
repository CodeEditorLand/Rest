//! # NLS::Replace::Tests: a bundle with the outer and inner keys the nested-call probes translate

use bbtree::unsync::BBTreeMap;

use super::Rewrite::Fn::Fn as Rewrite;

/// A bundle with the outer and inner keys the nested-call probes translate.
fn Bundle() -> BBTreeMap<String, String> {
	let mut Map = BBTreeMap::new();

	Map.insert("outer".to_string(), "Outer {0}".to_string());

	Map.insert("inner".to_string(), "Inner {0}".to_string());

	Map
}

/// A nested `localize` call in a trailing argument is rewritten before the
/// outer runtime formatter embeds the argument text: no loader call survives.
#[test]
fn nested_localize_in_trailing_argument_is_rewritten() {
	let Out = Rewrite(
		"const Text = localize('outer', 'Outer {0}', localize('inner', 'Inner {0}', name));\n",
		&Bundle(),
	);

	assert!(!Out.contains("localize("), "a nested call survived: {Out}");

	assert!(Out.contains("'Outer {0}'"), "outer message missing: {Out}");

	assert!(Out.contains("'Inner {0}'"), "inner message missing: {Out}");

	assert_eq!(
		Out.matches("((m,a)=>").count(),
		2,
		"both calls use the inline formatter: {Out}"
	);
}

/// A nested `localize2` call is rewritten to its `{ value, original }`
/// runtime form before the outer call embeds it.
#[test]
fn nested_localize2_in_trailing_argument_is_rewritten() {
	let Out = Rewrite(
		"const Text = localize('outer', 'Outer {0}', localize2('inner', 'Inner {0}', name));\n",
		&Bundle(),
	);

	assert!(!Out.contains("localize("), "a nested call survived: {Out}");

	assert!(!Out.contains("localize2("), "a nested localize2 survived: {Out}");

	assert!(
		Out.contains("((m,o,a)=>{"),
		"the inner call uses the two-value formatter: {Out}"
	);

	assert!(Out.contains("'Inner {0}'"), "inner message missing: {Out}");

	assert_eq!(
		Out.matches("((m,a)=>").count(),
		1,
		"only the outer call uses the one-value formatter: {Out}"
	);
}

/// A nested call whose own arguments are literals is formatted at build time
/// before the outer call embeds its text.
#[test]
fn nested_static_localize_is_formatted_before_embedding() {
	let Out = Rewrite(
		"const Text = localize('outer', 'Outer {0}', localize('inner', 'Inner {0}', 'x'));\n",
		&Bundle(),
	);

	assert!(!Out.contains("localize("), "a nested call survived: {Out}");

	assert!(
		Out.contains("'Inner x'"),
		"the nested literal call was not formatted: {Out}"
	);
}

/// A nested call whose key is not in the bundle stays exactly as written.
#[test]
fn unknown_nested_localize_is_left_as_written() {
	let Out = Rewrite(
		"const Text = localize('outer', 'Outer {0}', localize('missing', 'Missing'));\n",
		&Bundle(),
	);

	assert!(
		Out.contains("localize('missing', 'Missing')"),
		"an unknown nested call was changed: {Out}"
	);

	assert!(
		!Out.contains("localize('outer'"),
		"the outer call was not replaced: {Out}"
	);
}
