//! # Test::Hoist: declarations move, their bytes do not change
//!
//! ## What this is
//!
//! `Hoist::Fn` over a module with a declaration after a call, two declarations,
//! a nested declaration that must stay put, and a module with none.
//!
//! ## Why it exists
//!
//! A hoist that rewrites the declaration text would be a second parser. This
//! one moves the bytes it read, so `DeclarationTextIsPreserved` compares the
//! moved text exactly.
//!
//! ## What it refuses
//!
//! - A nested declaration moved to the top level: that would change its scope.
//! - A second hoist that duplicates the declarations.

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

#[test]
fn ModuleWithoutDeclarationIsAbsent() {
	assert_eq!(
		Hoist::Fn("const a = 1;\n").expect("the module parses"),
		Hoist::Outcome::Absent
	);
}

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

#[test]
fn ParseErrorIsRefused() {
	assert!(Hoist::Fn("function (").is_err());
}
