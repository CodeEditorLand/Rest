//! # Test::Style: the CSS provider compiles what it claims to
//!
//! ## What this is
//!
//! Compiles a stylesheet that uses nesting - a feature that has to be *lowered*
//! rather than copied - and asserts the flattened selector appears.
//!
//! ## Why it exists
//!
//! A provider that returns its input unchanged would pass any test that only
//! checks for output. Nesting is the smallest input that proves the stylesheet
//! was actually parsed and transformed, and minification proves the printer
//! honours its option.
//!
//! ## What it refuses
//!
//! - A copied result: the assertion looks for a selector the input does not
//!   contain.
//! - A silent error: parse and print failures are returned, never swallowed.

use Library::Style::Compile;

#[test]
fn LowersNestingAndMinifies() {
	let Text =
		".Outer {\n\tcolor: red;\n\n\t& .Inner {\n\t\tcolor: blue;\n\t}\n}\n";

	let Compiled = Compile::Fn(Text, true).expect("the stylesheet compiles");

	// Nesting is lowered into a descendant selector, which the source does not
	// contain as written.
	assert!(
		Compiled.Code.contains(".Outer .Inner"),
		"nesting is lowered: {}",
		Compiled.Code
	);

	assert!(
		!Compiled.Code.contains('\n'),
		"minified output carries no newlines: {}",
		Compiled.Code
	);

	let Plain = Compile::Fn(Text, false).expect("the stylesheet compiles");

	assert!(
		Plain.Code.len() > Compiled.Code.len(),
		"unminified output is larger: {} vs {}",
		Plain.Code.len(),
		Compiled.Code.len()
	);
}
