//! # Test::Style: the CSS provider compiles what it claims to
//!
//! ## Contract
//!
//! - Suite over `Style::Compile::Fn(<Text>, <Minify>, <Targets>)`: the same
//!   nested stylesheet compiles three ways - a modern target keeps the nesting,
//!   a target including `Features::Nesting` lowers it to `.Outer .Inner`, and
//!   minification on the older target emits no newline and fewer bytes.
//! - `MUST` honour `Targets`: the modern and older outputs differ on the same
//!   input (mechanism: `Targets::include`).
//! - `MUST` keep minification a separate axis from target lowering (mechanism:
//!   `Compile::Fn` third argument).
//!
//! ## Limits
//!
//! - Compiles one nested stylesheet; no other CSS feature or syntax is
//!   exercised.
//! - Does not assert the source map, which `Style::Compile` always reports as
//!   `None`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use lightningcss::targets::{Features, Targets};
use LibraryRest::Style::Compile;

/// A target set that has to lower nesting.
///
/// `Targets::include` forces a transform without naming browsers, which avoids
/// the crate's `browserslist` feature and states the requirement directly: this
/// output must not contain nesting.
fn Older() -> Targets {
	Targets {
		browsers:None,

		exclude:Features::empty(),

		include:Features::Nesting,
	}
}

/// A modern target keeps nesting, an older target lowers it, and minification
/// removes newlines and shrinks the output.
#[test]
fn LowersNestingForATargetThatNeedsIt() {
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
