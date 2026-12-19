//! # Test::Hoist: declarations move, their bytes do not change
//!
//! ## Contract
//!
//! - Suite over `Hoist::Fn(<Text>) -> Result<Outcome, _>`: a top-level function
//!   declaration moves ahead of a call with the marker prepended, its text is
//!   preserved byte for byte, two declarations keep their order, a nested
//!   declaration stays in place, a module without a declaration reports
//!   `Absent`, a second hoist reports `AlreadyPresent`, and a parse error is
//!   returned as `Err`.
//! - Refuses to move a nested declaration to the top level (mechanism:
//!   `NestedDeclarationStaysPut`).
//! - Refuses a second hoist that duplicates declarations (mechanism:
//!   `Outcome::AlreadyPresent`).
//!
//! ## Limits
//!
//! - Tests function declarations only; other declaration kinds are not
//!   exercised here.
//! - Compares declaration text and ordering, not the full output formatting.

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

use Rest::Hoist;

/// A top-level declaration moves before the call with the marker prepended.
#[test]
fn DeclarationMovesToTheFront() {
	let Outcome = Hoist::Fn("console.log(1);\nfunction f() { return 1; }\n")
		.expect("the module parses");

	let Text = match Outcome {
		Hoist::Outcome::Hoisted(Each) => Each,

		Other => {
			panic!("expected a hoist, got {:?}", Other);
		},
	};

	assert!(Text.starts_with(Hoist::Marker));

	assert!(Text.contains("function f() { return 1; }"));

	assert!(
		Text.find("function f()").expect("the declaration is present")
			< Text.find("console.log(1);").expect("the call is present")
	);
}

/// The moved declaration's bytes are preserved exactly.
#[test]
fn DeclarationTextIsPreserved() {
	match Hoist::Fn(
		"function f(a, b) {\n    return a + b;\n}\nconst x = f(1, 2);\n",
	)
	.expect("the module parses")
	{
		Hoist::Outcome::Hoisted(Each) => {
			assert!(Each.contains("function f(a, b) {\n    return a + b;\n}"));
		},

		Other => {
			panic!("expected a hoist, got {:?}", Other);
		},
	}
}

/// Two hoisted declarations keep their relative order.
#[test]
fn TwoDeclarationsKeepTheirOrder() {
	match Hoist::Fn("function a() {}\nfunction b() {}\nconst c = 1;\n")
		.expect("the module parses")
	{
		Hoist::Outcome::Hoisted(Each) => {
			assert!(
				Each.find("function a").expect("a")
					< Each.find("function b").expect("b")
			);
		},

		Other => {
			panic!("expected a hoist, got {:?}", Other);
		},
	}
}

/// A nested declaration stays inside its enclosing function.
#[test]
fn NestedDeclarationStaysPut() {
	match Hoist::Fn("function outer() {\n    function inner() {}\n}\n")
		.expect("the module parses")
	{
		Hoist::Outcome::Hoisted(Each) => {
			assert!(Each.contains("    function inner() {}"));
		},

		Other => {
			panic!("expected a hoist, got {:?}", Other);
		},
	}
}

/// A module with no declaration reports `Absent`.
#[test]
fn ModuleWithoutDeclarationIsAbsent() {
	assert_eq!(
		Hoist::Fn("const a = 1;\n").expect("the module parses"),
		Hoist::Outcome::Absent
	);
}

/// Hoisting already hoisted text reports `AlreadyPresent`.
#[test]
fn SecondHoistIsAlreadyPresent() {
	let First = match Hoist::Fn("function f() {}\nconst a = 1;\n")
		.expect("the module parses")
	{
		Hoist::Outcome::Hoisted(Each) => Each,

		Other => {
			panic!("expected a hoist, got {:?}", Other);
		},
	};

	assert_eq!(
		Hoist::Fn(&First).expect("the module parses"),
		Hoist::Outcome::AlreadyPresent
	);
}

/// Text that does not parse returns an error.
#[test]
fn ParseErrorIsRefused() {
	assert!(Hoist::Fn("function (").is_err());
}
