//! # Test::Style::LowersNestingForATargetThatNeedsIt: a modern target keeps nesting, an older target lowers it, and minification removes newlines and shrinks the output

/// A modern target keeps nesting, an older target lowers it, and minification
/// removes newlines and shrinks the output.
#[test]
pub fn Fn() {
	let Text =
		".Outer {\n\tcolor: red;\n\n\t& .Inner {\n\t\tcolor: blue;\n\t}\n}\n";

	// A modern target keeps the nesting: there is nothing to lower for an
	// engine that understands it.
	let Modern = Compile::Fn(Text, false, Targets::default())
		.expect("the stylesheet compiles");

	assert!(
		Modern.Code.contains("& .Inner"),
		"a modern target keeps nesting: {}",
		Modern.Code
	);

	// An older target has to flatten it, and the flattened selector is one the
	// source does not contain as written.
	let Lowered =
		Compile::Fn(Text, false, Older()).expect("the stylesheet compiles");

	assert!(
		Lowered.Code.contains(".Outer .Inner"),
		"an older target lowers nesting: {}",
		Lowered.Code
	);

	// Minification is a separate axis and must still apply.
	let Minified =
		Compile::Fn(Text, true, Older()).expect("the stylesheet compiles");

	assert!(
		!Minified.Code.contains('\n'),
		"minified output carries no newlines: {}",
		Minified.Code
	);

	assert!(
		Minified.Code.len() < Lowered.Code.len(),
		"minified is smaller than lowered: {} vs {}",
		Minified.Code.len(),
		Lowered.Code.len()
	);
}

use lightningcss::targets::{Features, Targets};
use LibraryRest::Style::Compile;

use crate::Support::Older::Fn as Older;
